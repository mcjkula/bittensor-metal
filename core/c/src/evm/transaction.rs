//! The EVM transaction exports: signing hashes, signing, signed encodings and sender recovery,
//! and the mirrors of the header's transaction carriers.

use core::mem::offset_of;
use core::ptr::NonNull;

use evm::transaction::sender::{self, RecoverSenderError};
use evm::transaction::{
    self, Eip1559, Eip2930, Eip7702, HashError, Legacy, SignError, SignedEncodeError, Transaction,
};

use crate::admission;
use crate::crypto::ecdsa::{EcdsaPrivateKey, EcdsaSignature, H256};
use crate::evm::{H160, OptionalH160};
use crate::range::{Extent, Separated};
use crate::scale::U256;
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// The 256-bit fields between the chain id and the destination of a legacy or EIP-2930
/// transaction: the nonce, the gas price and the gas limit.
const LEGACY_QUANTITIES_BEFORE_TO: usize = 3;

/// The 256-bit fields between the chain id and the destination of an EIP-1559 or EIP-7702
/// transaction: the nonce, the two fees and the gas limit.
const FEE_MARKET_QUANTITIES_BEFORE_TO: usize = 4;

/// Most slices a transaction carrier lends: the data, the access list and the authorization
/// list.
const MAX_LENT: usize = 3;

/// A legacy transaction (`BittensorMetalEvmLegacyTransaction`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EvmLegacyTransaction {
    /// The EIP-155 chain id.
    pub chain_id: u64,
    /// The nonce.
    pub nonce_le: U256,
    /// The gas price.
    pub gas_price_le: U256,
    /// The gas limit.
    pub gas_limit_le: U256,
    /// The destination; absent for a contract creation.
    pub to: OptionalH160,
    /// The value.
    pub value_le: U256,
    /// The call data.
    pub data: Slice,
}

/// An EIP-2930 transaction (`BittensorMetalEvmEip2930Transaction`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EvmEip2930Transaction {
    /// The chain id.
    pub chain_id: u64,
    /// The nonce.
    pub nonce_le: U256,
    /// The gas price.
    pub gas_price_le: U256,
    /// The gas limit.
    pub gas_limit_le: U256,
    /// The destination; absent for a contract creation.
    pub to: OptionalH160,
    /// The value.
    pub value_le: U256,
    /// The call data.
    pub data: Slice,
    /// The access list; `{NULL, 0}` is the empty list.
    pub access_list_rlp: Slice,
}

/// An EIP-1559 transaction (`BittensorMetalEvmEip1559Transaction`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EvmEip1559Transaction {
    /// The chain id.
    pub chain_id: u64,
    /// The nonce.
    pub nonce_le: U256,
    /// The priority fee per gas.
    pub max_priority_fee_per_gas_le: U256,
    /// The fee cap per gas.
    pub max_fee_per_gas_le: U256,
    /// The gas limit.
    pub gas_limit_le: U256,
    /// The destination; absent for a contract creation.
    pub to: OptionalH160,
    /// The value.
    pub value_le: U256,
    /// The call data.
    pub data: Slice,
    /// The access list; `{NULL, 0}` is the empty list.
    pub access_list_rlp: Slice,
}

/// An EIP-7702 transaction (`BittensorMetalEvmEip7702Transaction`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EvmEip7702Transaction {
    /// The chain id.
    pub chain_id: u64,
    /// The nonce.
    pub nonce_le: U256,
    /// The priority fee per gas.
    pub max_priority_fee_per_gas_le: U256,
    /// The fee cap per gas.
    pub max_fee_per_gas_le: U256,
    /// The gas limit.
    pub gas_limit_le: U256,
    /// The destination; absent for a contract creation.
    pub to: OptionalH160,
    /// The value.
    pub value_le: U256,
    /// The call data.
    pub data: Slice,
    /// The access list; `{NULL, 0}` is the empty list.
    pub access_list_rlp: Slice,
    /// The canonical RLP list of 1 to 255 authorizations.
    pub authorization_list_rlp: Slice,
}

/// The alignment of every transaction carrier: that of its widest member, as in C.
const CARRIER_ALIGN: usize =
    if align_of::<u64>() > align_of::<Slice>() { align_of::<u64>() } else { align_of::<Slice>() };

const _: () = assert!(
    align_of::<EvmLegacyTransaction>() == CARRIER_ALIGN
        && align_of::<EvmEip2930Transaction>() == CARRIER_ALIGN
        && align_of::<EvmEip1559Transaction>() == CARRIER_ALIGN
        && align_of::<EvmEip7702Transaction>() == CARRIER_ALIGN,
    "EVM transaction carrier alignments"
);

const _: () = assert!(
    is_carrier(
        offset_of!(EvmLegacyTransaction, to),
        offset_of!(EvmLegacyTransaction, value_le),
        offset_of!(EvmLegacyTransaction, data),
        LEGACY_QUANTITIES_BEFORE_TO,
        1,
        size_of::<EvmLegacyTransaction>(),
    ) && is_carrier(
        offset_of!(EvmEip2930Transaction, to),
        offset_of!(EvmEip2930Transaction, value_le),
        offset_of!(EvmEip2930Transaction, data),
        LEGACY_QUANTITIES_BEFORE_TO,
        2,
        size_of::<EvmEip2930Transaction>(),
    ) && is_carrier(
        offset_of!(EvmEip1559Transaction, to),
        offset_of!(EvmEip1559Transaction, value_le),
        offset_of!(EvmEip1559Transaction, data),
        FEE_MARKET_QUANTITIES_BEFORE_TO,
        2,
        size_of::<EvmEip1559Transaction>(),
    ) && is_carrier(
        offset_of!(EvmEip7702Transaction, to),
        offset_of!(EvmEip7702Transaction, value_le),
        offset_of!(EvmEip7702Transaction, data),
        FEE_MARKET_QUANTITIES_BEFORE_TO,
        3,
        size_of::<EvmEip7702Transaction>(),
    ),
    "EVM transaction carrier layouts"
);

/// A transaction carrier of the header.
trait Carrier: Copy {
    /// The slices the carrier lends, in field order; unused slots hold no bytes.
    fn lent(&self) -> [Extent; MAX_LENT];

    /// The transaction the carrier describes, once its slices are admitted with the call's
    /// other buffers.
    ///
    /// # Errors
    ///
    /// [`Status::InvalidArgument`] when the destination flag is neither true nor false, or a
    /// slice has no address interval.
    ///
    /// # Safety
    ///
    /// Every slice of the carrier describes caller memory that nothing writes for `'call`.
    unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status>;
}

impl Carrier for EvmLegacyTransaction {
    fn lent(&self) -> [Extent; MAX_LENT] {
        [self.data.extent(), unused(), unused()]
    }

    unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status> {
        let to = self.to.address()?;
        // SAFETY: the caller of `transaction` upholds the contract for every slice.
        let data = unsafe { admission::input(self.data) }?;
        Ok(Transaction::Legacy(Legacy {
            chain_id: self.chain_id,
            nonce_le: self.nonce_le.bytes,
            gas_price_le: self.gas_price_le.bytes,
            gas_limit_le: self.gas_limit_le.bytes,
            to,
            value_le: self.value_le.bytes,
            data,
        }))
    }
}

impl Carrier for EvmEip2930Transaction {
    fn lent(&self) -> [Extent; MAX_LENT] {
        [self.data.extent(), self.access_list_rlp.extent(), unused()]
    }

    unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status> {
        let to = self.to.address()?;
        // SAFETY: the caller of `transaction` upholds the contract for every slice.
        let data = unsafe { admission::input(self.data) }?;
        // SAFETY: as above.
        let access_list_rlp = unsafe { admission::input(self.access_list_rlp) }?;
        Ok(Transaction::Eip2930(Eip2930 {
            chain_id: self.chain_id,
            nonce_le: self.nonce_le.bytes,
            gas_price_le: self.gas_price_le.bytes,
            gas_limit_le: self.gas_limit_le.bytes,
            to,
            value_le: self.value_le.bytes,
            data,
            access_list_rlp,
        }))
    }
}

impl Carrier for EvmEip1559Transaction {
    fn lent(&self) -> [Extent; MAX_LENT] {
        [self.data.extent(), self.access_list_rlp.extent(), unused()]
    }

    unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status> {
        let to = self.to.address()?;
        // SAFETY: the caller of `transaction` upholds the contract for every slice.
        let data = unsafe { admission::input(self.data) }?;
        // SAFETY: as above.
        let access_list_rlp = unsafe { admission::input(self.access_list_rlp) }?;
        Ok(Transaction::Eip1559(Eip1559 {
            chain_id: self.chain_id,
            nonce_le: self.nonce_le.bytes,
            max_priority_fee_per_gas_le: self.max_priority_fee_per_gas_le.bytes,
            max_fee_per_gas_le: self.max_fee_per_gas_le.bytes,
            gas_limit_le: self.gas_limit_le.bytes,
            to,
            value_le: self.value_le.bytes,
            data,
            access_list_rlp,
        }))
    }
}

impl Carrier for EvmEip7702Transaction {
    fn lent(&self) -> [Extent; MAX_LENT] {
        [self.data.extent(), self.access_list_rlp.extent(), self.authorization_list_rlp.extent()]
    }

    unsafe fn transaction<'call>(&self) -> Result<Transaction<'call>, Status> {
        let to = self.to.address()?;
        // SAFETY: the caller of `transaction` upholds the contract for every slice.
        let data = unsafe { admission::input(self.data) }?;
        // SAFETY: as above.
        let access_list_rlp = unsafe { admission::input(self.access_list_rlp) }?;
        // SAFETY: as above.
        let authorization_list_rlp = unsafe { admission::input(self.authorization_list_rlp) }?;
        Ok(Transaction::Eip7702(Eip7702 {
            chain_id: self.chain_id,
            nonce_le: self.nonce_le.bytes,
            max_priority_fee_per_gas_le: self.max_priority_fee_per_gas_le.bytes,
            max_fee_per_gas_le: self.max_fee_per_gas_le.bytes,
            gas_limit_le: self.gas_limit_le.bytes,
            to,
            value_le: self.value_le.bytes,
            data,
            access_list_rlp,
            authorization_list_rlp,
        }))
    }
}

/// Generates the three exports of one transaction carrier.
macro_rules! transaction_exports {
    ($carrier:ty, $sign:ident, $signing_hash:ident, $signed_encode:ident) => {
        /// Writes to `out` the transaction signed with `*private_key`, and its length to
        /// `out_written`.
        ///
        /// An empty `out` receives a bound on the length without the key being read; a short
        /// nonempty `out` receives nothing, and `out_written` the exact length.
        ///
        /// # Safety
        ///
        /// `transaction` and `private_key`, when not null, are valid for a read, and every
        /// slice of the transaction describes readable caller memory; `out` describes writable
        /// caller memory; `out_written`, when not null, is valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $sign(
            transaction: Option<NonNull<$carrier>>,
            private_key: Option<NonNull<EcdsaPrivateKey>>,
            output: MutSlice,
            out_written: Option<NonNull<usize>>,
        ) -> Status {
            // SAFETY: the caller's guarantees pass on unchanged.
            Status::from_result(unsafe { sign(transaction, private_key, output, out_written) })
        }

        /// Writes to `out_hash` the hash a signer of the transaction signs.
        ///
        /// # Safety
        ///
        /// `transaction`, when not null, is valid for a read, and every slice of it describes
        /// readable caller memory; `out_hash`, when not null, is valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $signing_hash(
            transaction: Option<NonNull<$carrier>>,
            out_hash: Option<NonNull<H256>>,
        ) -> Status {
            // SAFETY: the caller's guarantees pass on unchanged.
            Status::from_result(unsafe { signing_hash(transaction, out_hash) })
        }

        /// Writes to `out` the transaction with `*signature` attached, and its length to
        /// `out_written`; a short `out` receives nothing, and `out_written` the length.
        ///
        /// # Safety
        ///
        /// `transaction` and `signature`, when not null, are valid for a read, and every slice
        /// of the transaction describes readable caller memory; `out` describes writable caller
        /// memory; `out_written`, when not null, is valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $signed_encode(
            transaction: Option<NonNull<$carrier>>,
            signature: Option<NonNull<EcdsaSignature>>,
            output: MutSlice,
            out_written: Option<NonNull<usize>>,
        ) -> Status {
            // SAFETY: the caller's guarantees pass on unchanged.
            Status::from_result(unsafe {
                signed_encode(transaction, signature, output, out_written)
            })
        }
    };
}

transaction_exports!(
    EvmLegacyTransaction,
    bittensor_metal_evm_legacy_transaction_sign,
    bittensor_metal_evm_legacy_transaction_signing_hash,
    bittensor_metal_evm_legacy_transaction_signed_encode
);
transaction_exports!(
    EvmEip2930Transaction,
    bittensor_metal_evm_eip2930_transaction_sign,
    bittensor_metal_evm_eip2930_transaction_signing_hash,
    bittensor_metal_evm_eip2930_transaction_signed_encode
);
transaction_exports!(
    EvmEip1559Transaction,
    bittensor_metal_evm_eip1559_transaction_sign,
    bittensor_metal_evm_eip1559_transaction_signing_hash,
    bittensor_metal_evm_eip1559_transaction_signed_encode
);
transaction_exports!(
    EvmEip7702Transaction,
    bittensor_metal_evm_eip7702_transaction_sign,
    bittensor_metal_evm_eip7702_transaction_signing_hash,
    bittensor_metal_evm_eip7702_transaction_signed_encode
);

/// The extent of a slot that lends nothing.
fn unused() -> Extent {
    Extent::pointee::<u8>(None)
}

/// Admits an aligned header-struct carrier pointer and reads the carrier.
///
/// # Safety
///
/// `pointer`, when not null, is valid for reads of the carrier for `'call`, and nothing writes
/// it meanwhile.
unsafe fn carrier<'call, C: Carrier>(
    pointer: Option<NonNull<C>>,
) -> Result<(NonNull<C>, &'call C), Status> {
    let admitted = slice::aligned(pointer).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read.
    let value = unsafe { admitted.as_ref() };
    Ok((admitted, value))
}

/// The borrowed extents of a call on a carrier: the carrier, its slices, then `last`.
fn borrowed<C: Carrier>(pointer: NonNull<C>, value: &C, last: Extent) -> [Extent; MAX_LENT + 2] {
    let [data, access, authorizations] = value.lent();
    [Extent::pointee(Some(pointer)), data, access, authorizations, last]
}

/// The transaction sign exports with `?`.
///
/// # Safety
///
/// As the transaction sign exports.
unsafe fn sign<C: Carrier>(
    transaction: Option<NonNull<C>>,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the read.
    let (pointer, value) = unsafe { carrier(transaction) }?;
    let key = admission::admitted(private_key)?;
    let written = admission::admitted(out_written)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(written))],
        borrowed(pointer, value, Extent::pointee(Some(key))),
    )?;
    // SAFETY: the slices are separated from the outputs, and the caller guarantees them.
    let lent = unsafe { value.transaction() }?;
    // SAFETY: all buffers are admitted and separated.
    unsafe { sign_tx(&lent, key, output, written, separated) }
}

/// Signs an unpacked [`Transaction`] out of line so all four transaction types share one body.
///
/// # Safety
///
/// `key`, `out` and `written` are admitted and separated by `separated`.
// reason: collapses 4 monomorphized copies of EVM transaction signing into 1 symbol on Cortex-M33.
#[inline(never)]
unsafe fn sign_tx(
    lent: &Transaction<'_>,
    key: NonNull<EcdsaPrivateKey>,
    output: MutSlice,
    written: NonNull<usize>,
    separated: Separated,
) -> Result<(), Status> {
    // SAFETY: the bytes are separated from every other buffer of the call, and the caller
    // guarantees they are valid for writes.
    let encoded = unsafe { admission::output(output, separated) }?;
    // SAFETY: the pointer is admitted and separated from the outputs, and the caller guarantees
    // the reads.
    let signer = unsafe { crate::evm::lent_key(key) };
    let signed = transaction::sign(lent, signer, encoded);
    let (size, outcome) = match signed {
        Ok(size) => (size, Ok(())),
        Err(SignError::OutputTooSmall { required }) => (required, Err(Status::OutputTooSmall)),
        Err(SignError::InvalidChainId | SignError::InvalidPrivateKey) => {
            return Err(Status::EvmInvalidInput);
        }
        Err(SignError::InvalidTransaction(_) | SignError::LengthOverflow) => {
            return Err(Status::EvmTransactionMalformed);
        }
    };
    // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
    // guarantees the write.
    unsafe { admission::put(written, size) };
    outcome
}

/// The transaction signing-hash exports with `?`.
///
/// # Safety
///
/// As the transaction signing-hash exports.
unsafe fn signing_hash<C: Carrier>(
    transaction: Option<NonNull<C>>,
    out_hash: Option<NonNull<H256>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the read.
    let (pointer, value) = unsafe { carrier(transaction) }?;
    let output = admission::admitted(out_hash)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], borrowed(pointer, value, unused()))?;
    // SAFETY: the slices are separated from the output, and the caller guarantees them.
    let lent = unsafe { value.transaction() }?;
    // SAFETY: `out` is admitted and separated from the transaction buffers.
    unsafe { signing_hash_tx(&lent, output) }
}

/// Computes the signing hash of an unpacked [`Transaction`] out of line so all four transaction
/// types share one body.
///
/// # Safety
///
/// `out` is admitted and separated from every input of `lent`.
// reason: collapses 4 monomorphized copies of EVM signing-hash computation into 1 symbol on Cortex-M33.
#[inline(never)]
unsafe fn signing_hash_tx(lent: &Transaction<'_>, output: NonNull<H256>) -> Result<(), Status> {
    let bytes = transaction::signing_hash(lent).map_err(hash_status)?;
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write.
    unsafe { admission::put(output, H256 { bytes }) };
    Ok(())
}

/// The transaction signed-encode exports with `?`.
///
/// # Safety
///
/// As the transaction signed-encode exports.
unsafe fn signed_encode<C: Carrier>(
    transaction: Option<NonNull<C>>,
    signature: Option<NonNull<EcdsaSignature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the read.
    let (pointer, value) = unsafe { carrier(transaction) }?;
    let signature = admission::admitted(signature)?;
    let written = admission::admitted(out_written)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(written))],
        borrowed(pointer, value, Extent::pointee(Some(signature))),
    )?;
    // SAFETY: the slices are separated from the outputs, and the caller guarantees them.
    let lent = unsafe { value.transaction() }?;
    // SAFETY: all buffers are admitted and separated.
    unsafe { signed_encode_tx(&lent, signature, output, written, separated) }
}

/// Attaches `signature` to an unpacked [`Transaction`] out of line so all four transaction types
/// share one body.
///
/// # Safety
///
/// `signature`, `out` and `written` are admitted and separated by `separated`.
// reason: collapses 4 monomorphized copies of EVM signed-transaction encoding into 1 symbol on Cortex-M33.
#[inline(never)]
unsafe fn signed_encode_tx(
    lent: &Transaction<'_>,
    signature: NonNull<EcdsaSignature>,
    output: MutSlice,
    written: NonNull<usize>,
    separated: Separated,
) -> Result<(), Status> {
    // SAFETY: the pointer is admitted, separated from writable buffers, and `EcdsaSignature` has
    // alignment 1.
    let bytes = &unsafe { signature.as_ref() }.bytes;
    let required = match transaction::signed_encode(lent, bytes, &mut []) {
        Ok(required) | Err(SignedEncodeError::OutputTooSmall { required }) => required,
        Err(SignedEncodeError::InvalidChainId | SignedEncodeError::InvalidScalar(_)) => {
            return Err(Status::EvmInvalidInput);
        }
        Err(SignedEncodeError::InvalidSignature) => return Err(Status::EvmInvalidSignature),
        Err(SignedEncodeError::InvalidTransaction(_) | SignedEncodeError::LengthOverflow) => {
            return Err(Status::EvmTransactionMalformed);
        }
    };
    if output.len < required {
        // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
        // guarantees the write.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the bytes are separated from every other buffer, hold `required`, and the caller
    // guarantees they are valid for writes; zeroing the prefix initializes caller memory before
    // forming `&mut [u8]`.
    let encoded = unsafe { admission::output_zeroed(output, required, separated) }?;
    let (size, outcome) = match transaction::signed_encode(lent, bytes, encoded) {
        Ok(size) => (size, Ok(())),
        Err(SignedEncodeError::OutputTooSmall { required: needed }) => {
            (needed, Err(Status::OutputTooSmall))
        }
        Err(SignedEncodeError::InvalidChainId | SignedEncodeError::InvalidScalar(_)) => {
            return Err(Status::EvmInvalidInput);
        }
        Err(SignedEncodeError::InvalidSignature) => return Err(Status::EvmInvalidSignature),
        Err(SignedEncodeError::InvalidTransaction(_) | SignedEncodeError::LengthOverflow) => {
            return Err(Status::EvmTransactionMalformed);
        }
    };
    // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
    // guarantees the write.
    unsafe { admission::put(written, size) };
    outcome
}

/// Writes to `out_sender` the sender of the signed EIP-155 legacy or EIP-2718 typed transaction
/// `signed_transaction`.
///
/// # Safety
///
/// `signed_transaction` describes readable caller memory; `out_sender`, when not null, is valid
/// for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_transaction_sender_recover(
    signed_transaction: Slice,
    out_sender: Option<NonNull<H160>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sender_recover(signed_transaction, out_sender) })
}

/// [`bittensor_metal_evm_transaction_sender_recover`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_transaction_sender_recover`].
unsafe fn sender_recover(
    signed_transaction: Slice,
    out_sender: Option<NonNull<H160>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_sender)?;
    // SAFETY: the caller guarantees `signed_transaction` is valid for the call.
    let signed = unsafe { admission::input(signed_transaction) }?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [signed_transaction.extent()])?;
    let bytes = sender::recover(signed).map_err(sender_status)?;
    // SAFETY: the pointer is admitted, separated from the input, and the caller guarantees the
    // write.
    unsafe { admission::put(output, H160 { bytes }) };
    Ok(())
}

/// The status for a transaction with no signing hash.
const fn hash_status(failure: HashError) -> Status {
    match failure {
        HashError::InvalidChainId => Status::EvmInvalidInput,
        HashError::InvalidAccessList(_)
        | HashError::InvalidAuthorizationList(_)
        | HashError::LengthOverflow => Status::EvmTransactionMalformed,
    }
}

/// The status for a signed transaction with no sender.
const fn sender_status(failure: RecoverSenderError) -> Status {
    match failure {
        RecoverSenderError::InvalidSignature => Status::EvmInvalidSignature,
        RecoverSenderError::UnsupportedTransactionType => Status::EvmUnsupportedTransactionType,
        RecoverSenderError::InvalidAccessList(_)
        | RecoverSenderError::InvalidAuthorizationList(_)
        | RecoverSenderError::InvalidScalar(_)
        | RecoverSenderError::MalformedRlp(_)
        | RecoverSenderError::MalformedTransaction => Status::EvmTransactionMalformed,
    }
}

/// Whether a carrier with the destination at `to`, the value at `value`, the first slice at
/// `data`, `quantities` 256-bit fields after the chain id and `slices` slices, is `size` bytes
/// laid out as the header declares: no padding but before the first slice.
const fn is_carrier(
    to: usize,
    value: usize,
    data: usize,
    quantities: usize,
    slices: usize,
    size: usize,
) -> bool {
    let expected_to = after(size_of::<u64>(), quantities, size_of::<U256>());
    let expected_value = after(to, 1, size_of::<OptionalH160>());
    let expected_data = match after(value, 1, size_of::<U256>()) {
        Some(end) => end.checked_next_multiple_of(align_of::<Slice>()),
        None => None,
    };
    let expected_size = match after(data, slices, size_of::<Slice>()) {
        Some(end) => end.checked_next_multiple_of(CARRIER_ALIGN),
        None => None,
    };
    let head_matches = matches!(expected_to, Some(offset) if offset == to)
        && matches!(expected_value, Some(offset) if offset == value);
    head_matches
        && matches!(expected_data, Some(offset) if offset == data)
        && matches!(expected_size, Some(bytes) if bytes == size)
}

/// The offset after `count` fields of `field_size` bytes from `start`; absent past
/// `usize::MAX`.
const fn after(start: usize, count: usize, field_size: usize) -> Option<usize> {
    match count.checked_mul(field_size) {
        Some(len) => start.checked_add(len),
        None => None,
    }
}
