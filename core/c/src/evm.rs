//! The EVM exports for quantities, access lists, addresses and the account association, and the
//! mirrors of the header's EVM carriers.

use core::ptr::NonNull;

use crypto::secp256k1::PrivateKey;
use crypto::secp256k1::ecdsa::SignError;
use crypto::secp256k1::group::UncompressedDecodeError;
use crypto::secp256k1::scalar::PrivateKeyError;
use evm::access_list::{self, EncodeError};
use evm::association::{self, RecoverAddressError};
use evm::h160;

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::{EcdsaPrivateKey, EcdsaSignature, H256};
use crate::range::{Extent, Separated};
use crate::scale::U256;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

#[cfg(test)]
mod tests;
pub mod transaction;

/// Bytes of an uncompressed secp256k1 public key: the prefix 4, then x and y.
pub const PUBLIC_KEY_BYTES: usize = 65;

/// A 20-byte EVM address (`BittensorMetalH160`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct H160 {
    /// The address.
    pub bytes: [u8; h160::ADDRESS_BYTES],
}

/// EVM addresses a caller lends (`BittensorMetalH160Slice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct H160Slice {
    /// The first address; null when `len` is zero.
    pub ptr: *const H160,
    /// The count of addresses.
    pub len: usize,
}

/// 32-byte values a caller lends (`BittensorMetalH256Slice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct H256Slice {
    /// The first value; null when `len` is zero.
    pub ptr: *const H256,
    /// The count of values.
    pub len: usize,
}

/// Sizes a caller lends (`BittensorMetalSizeSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SizeSlice {
    /// The first size; null when `len` is zero.
    pub ptr: *const usize,
    /// The count of sizes.
    pub len: usize,
}

/// An address that may be absent (`BittensorMetalOptionalH160`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct OptionalH160 {
    /// The address; ignored when absent.
    pub value: H160,
    /// `BITTENSOR_METAL_TRUE` when present, `BITTENSOR_METAL_FALSE` when absent.
    pub present: u8,
}

const _: () = assert!(
    size_of::<H160>() == h160::ADDRESS_BYTES
        && align_of::<H160>() == 1
        && size_of::<OptionalH160>() == h160::ADDRESS_BYTES + 1
        && align_of::<OptionalH160>() == 1,
    "BittensorMetalH160 and BittensorMetalOptionalH160 layouts"
);

const _: () = assert!(
    size_of::<H160Slice>() == 2 * size_of::<usize>()
        && align_of::<H160Slice>() == align_of::<usize>()
        && size_of::<H256Slice>() == 2 * size_of::<usize>()
        && align_of::<H256Slice>() == align_of::<usize>()
        && size_of::<SizeSlice>() == 2 * size_of::<usize>()
        && align_of::<SizeSlice>() == align_of::<usize>(),
    "EVM slice layouts"
);

impl H160Slice {
    /// The address interval of the addresses.
    fn extent(self) -> Extent {
        Extent::elements(self.ptr, self.len)
    }

    /// The addresses; every failure is an invalid argument.
    ///
    /// # Safety
    ///
    /// As [`Slice::bytes`] for the `len` addresses at `ptr`.
    unsafe fn addresses<'call>(self) -> Result<&'call [[u8; h160::ADDRESS_BYTES]], Status> {
        let len = self.len.checked_mul(h160::ADDRESS_BYTES).ok_or(Status::InvalidArgument)?;
        // SAFETY: the caller of `addresses` upholds the contract for the same bytes.
        let bytes = unsafe { admission::input(Slice { ptr: self.ptr.cast::<u8>(), len }) }?;
        let (addresses, _) = bytes.as_chunks::<{ h160::ADDRESS_BYTES }>();
        Ok(addresses)
    }
}

impl H256Slice {
    /// The address interval of the values.
    fn extent(self) -> Extent {
        Extent::elements(self.ptr, self.len)
    }

    /// The values; every failure is an invalid argument.
    ///
    /// # Safety
    ///
    /// As [`Slice::bytes`] for the `len` values at `ptr`.
    unsafe fn values<'call>(self) -> Result<&'call [[u8; access_list::STORAGE_KEY_BYTES]], Status> {
        let len =
            self.len.checked_mul(access_list::STORAGE_KEY_BYTES).ok_or(Status::InvalidArgument)?;
        // SAFETY: the caller of `values` upholds the contract for the same bytes.
        let bytes = unsafe { admission::input(Slice { ptr: self.ptr.cast::<u8>(), len }) }?;
        let (values, _) = bytes.as_chunks::<{ access_list::STORAGE_KEY_BYTES }>();
        Ok(values)
    }
}

impl SizeSlice {
    /// The address interval of the sizes.
    fn extent(self) -> Extent {
        Extent::elements(self.ptr, self.len)
    }

    /// The sizes: empty when `len` is zero, invalid argument on null pointer or address overflow,
    /// and misaligned buffer on misalignment.
    ///
    /// # Safety
    ///
    /// When `len` is not zero and `ptr` is not null, `ptr` addresses `len` initialized sizes
    /// that nothing writes for `'call`.
    unsafe fn sizes<'call>(self) -> Result<&'call [usize], Status> {
        // SAFETY: the caller of `sizes` upholds the contract for the same elements.
        unsafe { admission::admitted_slice(self.ptr, self.len) }
    }
}

impl OptionalH160 {
    /// The address, absent for `BITTENSOR_METAL_FALSE`; any other flag is an invalid argument.
    const fn address(&self) -> Result<Option<[u8; h160::ADDRESS_BYTES]>, Status> {
        match self.present {
            0 => Ok(None),
            1 => Ok(Some(self.value.bytes)),
            _ => Err(Status::InvalidArgument),
        }
    }
}

/// Writes to `out_value_le` the little-endian form of the at most 32-byte big-endian quantity
/// `value_be`.
///
/// # Safety
///
/// `value_be` describes readable caller memory; `out_value_le`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_u256_from_big_endian(
    value_be: Slice,
    out_value_le: Option<NonNull<U256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { u256_from_big_endian(value_be, out_value_le) })
}

/// [`bittensor_metal_evm_u256_from_big_endian`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_u256_from_big_endian`].
unsafe fn u256_from_big_endian(
    value_be: Slice,
    out_value_le: Option<NonNull<U256>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees `value_be` is valid for the call.
    let big_endian = unsafe { admission::input(value_be) }?;
    let output = admission::admitted(out_value_le)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [value_be.extent()])?;
    let bytes = evm::transaction::u256_from_be(big_endian).ok_or(Status::EvmInvalidInput)?;
    // SAFETY: the pointer is admitted, separated from the input, and the caller guarantees it is
    // valid for a write; the carrier needs no alignment.
    unsafe { admission::put(output, U256 { bytes }) };
    Ok(())
}

/// Writes to `out` the canonical access list of `addresses` and `storage_keys`, and its length
/// to `out_written`.
///
/// Each address takes the next `storage_key_counts` keys. A short `out` receives nothing, and
/// `out_written` the length it needs.
///
/// # Safety
///
/// `addresses`, `storage_keys` and `storage_key_counts` describe readable caller memory; `out`
/// writable caller memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_access_list_encode(
    addresses: H160Slice,
    storage_keys: H256Slice,
    storage_key_counts: SizeSlice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        access_list_encode(addresses, storage_keys, storage_key_counts, output, out_written)
    })
}

/// [`bittensor_metal_evm_access_list_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_access_list_encode`].
unsafe fn access_list_encode(
    addresses: H160Slice,
    storage_keys: H256Slice,
    storage_key_counts: SizeSlice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the three inputs are valid for the call.
    let address_values = unsafe { addresses.addresses() }?;
    // SAFETY: as above.
    let key_values = unsafe { storage_keys.values() }?;
    // SAFETY: as above.
    let counts = unsafe { storage_key_counts.sizes() }?;
    let written = admission::admitted(out_written)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(written))],
        [addresses.extent(), storage_keys.extent(), storage_key_counts.extent()],
    )?;
    let required = match access_list::encode(address_values, key_values, counts, &mut []) {
        Ok(size) => size,
        Err(EncodeError::OutputTooSmall { required }) => required,
        Err(EncodeError::CountMismatch | EncodeError::LengthOverflow) => {
            return Err(Status::EvmInvalidInput);
        }
    };
    if output.len < required {
        // SAFETY: the pointer is admitted, separated from the inputs and the output, and the
        // caller guarantees the write.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the bytes are separated from every other buffer of the call, and hold `required`
    // bytes.
    let encoded = unsafe { admission::output_zeroed(output, required, separated) }?;
    let size = access_list::encode(address_values, key_values, counts, encoded)
        .map_err(|_failure| Status::OutputTooSmall)?;
    // SAFETY: the pointer is admitted, separated from the inputs and the output, and the caller
    // guarantees the write.
    unsafe { admission::put(written, size) };
    Ok(())
}

/// Writes to `out_address` the address of the uncompressed secp256k1 public key.
///
/// # Safety
///
/// `uncompressed_public_key`, when not null, is valid for a read of 65 bytes; `out_address`,
/// when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_h160_from_public_key(
    uncompressed_public_key: Option<NonNull<[u8; PUBLIC_KEY_BYTES]>>,
    out_address: Option<NonNull<H160>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { h160_from_public_key(uncompressed_public_key, out_address) })
}

/// [`bittensor_metal_evm_h160_from_public_key`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_h160_from_public_key`].
unsafe fn h160_from_public_key(
    uncompressed_public_key: Option<NonNull<[u8; PUBLIC_KEY_BYTES]>>,
    out_address: Option<NonNull<H160>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(uncompressed_public_key)?;
    let output = admission::admitted(out_address)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read.
    // SAFETY: the pointer is admitted, and the caller guarantees the read; byte arrays have
    // alignment 1.
    let encoded = unsafe { public_key.as_ref() };
    let bytes = h160::try_from_public_key(encoded).map_err(public_key_status)?;
    // SAFETY: the pointer is admitted, separated from the key, and the caller guarantees the
    // write.
    unsafe { admission::put(output, H160 { bytes }) };
    Ok(())
}

/// Writes to `out_address` the address of the private key.
///
/// # Safety
///
/// `private_key`, when not null, is valid for a read; `out_address`, when not null, for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_h160_from_private_key(
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    out_address: Option<NonNull<H160>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { h160_from_private_key(private_key, out_address) })
}

/// [`bittensor_metal_evm_h160_from_private_key`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_h160_from_private_key`].
unsafe fn h160_from_private_key(
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    out_address: Option<NonNull<H160>>,
) -> Result<(), Status> {
    let key = admission::admitted(private_key)?;
    let output = admission::admitted(out_address)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(key))])?;
    // SAFETY: the pointer is admitted and separated from the output, and the caller guarantees
    // the reads.
    let lent = unsafe { lent_key(key) };
    let bytes = h160::try_from_private_key(lent).map_err(private_key_status)?;
    // SAFETY: the pointer is admitted, separated from the key, and the caller guarantees the
    // write.
    unsafe { admission::put(output, H160 { bytes }) };
    Ok(())
}

/// Writes to `out_account_id` the Frontier account of the EVM address `*h160`.
///
/// # Safety
///
/// `h160`, when not null, is valid for a read; `out_account_id`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_account_id_from_h160(
    h160: Option<NonNull<H160>>,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { account_id_from_h160(h160, out_account_id) })
}

/// [`bittensor_metal_evm_account_id_from_h160`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_account_id_from_h160`].
unsafe fn account_id_from_h160(
    address: Option<NonNull<H160>>,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let address = admission::admitted(address)?;
    let output = admission::admitted(out_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(address))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `H160` has alignment 1.
    let H160 { bytes: address_bytes } = unsafe { address.as_ref() };
    let bytes = h160::to_account_id(address_bytes);
    // SAFETY: the pointer is admitted, separated from the address, and the caller guarantees the
    // write.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

/// Writes to `out_hash` the EIP-191 hash the association of `*hotkey` at `block_number` signs.
///
/// # Safety
///
/// `hotkey`, when not null, is valid for a read; `out_hash`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_association_message_hash(
    hotkey: Option<NonNull<AccountId32>>,
    block_number: u64,
    out_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { association_message_hash(hotkey, block_number, out_hash) })
}

/// [`bittensor_metal_evm_association_message_hash`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_association_message_hash`].
unsafe fn association_message_hash(
    hotkey: Option<NonNull<AccountId32>>,
    block_number: u64,
    out_hash: Option<NonNull<H256>>,
) -> Result<(), Status> {
    let hotkey = admission::admitted(hotkey)?;
    let output = admission::admitted(out_hash)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(hotkey))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `AccountId32` has
    // alignment 1.
    let AccountId32 { bytes: hotkey_bytes } = unsafe { hotkey.as_ref() };
    let bytes = association::message_hash(hotkey_bytes, block_number);
    // SAFETY: the pointer is admitted, separated from the hotkey, and the caller guarantees the
    // write.
    unsafe { admission::put(output, H256 { bytes }) };
    Ok(())
}

/// Writes to `out_signature` the association of `*hotkey` at `block_number` signed with
/// `*private_key`, with v of 27 to 30.
///
/// # Safety
///
/// `hotkey` and `private_key`, when not null, are valid for a read; `out_signature`, when not
/// null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_association_sign(
    hotkey: Option<NonNull<AccountId32>>,
    block_number: u64,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    out_signature: Option<NonNull<EcdsaSignature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        association_sign(hotkey, block_number, private_key, out_signature)
    })
}

/// [`bittensor_metal_evm_association_sign`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_association_sign`].
unsafe fn association_sign(
    hotkey: Option<NonNull<AccountId32>>,
    block_number: u64,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    out_signature: Option<NonNull<EcdsaSignature>>,
) -> Result<(), Status> {
    let hotkey = admission::admitted(hotkey)?;
    let key = admission::admitted(private_key)?;
    let output = admission::admitted(out_signature)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(hotkey)), Extent::pointee(Some(key))],
    )?;
    // SAFETY: the pointer is admitted, the carrier needs no alignment, and the caller guarantees
    // the read; nothing writes it during the call.
    let AccountId32 { bytes: hotkey_bytes } = unsafe { hotkey.as_ref() };
    // SAFETY: the pointer is admitted and separated from the output, and the caller guarantees
    // the reads.
    let lent = unsafe { lent_key(key) };
    let mut bytes = [0_u8; crypto::secp256k1::ecdsa::SIGNATURE_BYTES];
    association::sign(hotkey_bytes, block_number, lent, &mut bytes)
        .map_err(|SignError::InvalidPrivateKey| Status::EvmInvalidInput)?;
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees it is
    // valid for a write; the carrier needs no alignment.
    unsafe { admission::put(output, EcdsaSignature { bytes }) };
    Ok(())
}

/// Writes to `out_evm_key` the address whose association of `*hotkey` at `block_number` is
/// `*signature`.
///
/// # Safety
///
/// `hotkey` and `signature`, when not null, are valid for a read; `out_evm_key`, when not null,
/// for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_evm_association_recover(
    hotkey: Option<NonNull<AccountId32>>,
    block_number: u64,
    signature: Option<NonNull<EcdsaSignature>>,
    out_evm_key: Option<NonNull<H160>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        association_recover(hotkey, block_number, signature, out_evm_key)
    })
}

/// [`bittensor_metal_evm_association_recover`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_evm_association_recover`].
unsafe fn association_recover(
    hotkey: Option<NonNull<AccountId32>>,
    block_number: u64,
    signature: Option<NonNull<EcdsaSignature>>,
    out_evm_key: Option<NonNull<H160>>,
) -> Result<(), Status> {
    let hotkey = admission::admitted(hotkey)?;
    let signature = admission::admitted(signature)?;
    let output = admission::admitted(out_evm_key)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(hotkey)), Extent::pointee(Some(signature))],
    )?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `AccountId32` has
    // alignment 1.
    let AccountId32 { bytes: hotkey_bytes } = unsafe { hotkey.as_ref() };
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `EcdsaSignature` has
    // alignment 1.
    let EcdsaSignature { bytes: signature_bytes } = unsafe { signature.as_ref() };
    let bytes = association::recover(hotkey_bytes, block_number, signature_bytes)
        .map_err(recover_status)?;
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write.
    unsafe { admission::put(output, H160 { bytes }) };
    Ok(())
}

/// The private key a caller lends, borrowed where the caller keeps and wipes it.
///
/// # Safety
///
/// `pointer` is valid for reads of the private key for `'call`, and nothing writes it meanwhile.
const unsafe fn lent_key<'call>(pointer: NonNull<EcdsaPrivateKey>) -> &'call PrivateKey {
    // SAFETY: the key and its carrier are 32 bytes aligned to 1 (asserted below), so the cast
    // reads exactly the carrier; the caller guarantees the reads.
    unsafe { pointer.cast::<PrivateKey>().as_ref() }
}

const _: () = assert!(
    size_of::<PrivateKey>() == size_of::<EcdsaPrivateKey>()
        && align_of::<PrivateKey>() == align_of::<EcdsaPrivateKey>(),
    "a lent private key is read in place"
);

/// The status for a public key that is not an uncompressed curve point.
const fn public_key_status(failure: UncompressedDecodeError) -> Status {
    match failure {
        UncompressedDecodeError::InvalidPoint
        | UncompressedDecodeError::InvalidPrefix
        | UncompressedDecodeError::NonCanonical => Status::EvmInvalidInput,
    }
}

/// The status for a private key with no address.
const fn private_key_status(failure: PrivateKeyError) -> Status {
    match failure {
        PrivateKeyError::InvalidPrivateKey => Status::EvmInvalidInput,
    }
}

/// The status for an association that recovers no address.
const fn recover_status(failure: RecoverAddressError) -> Status {
    match failure {
        RecoverAddressError::InvalidScalar(_) | RecoverAddressError::InvalidSignature(_) => {
            Status::EvmInvalidSignature
        }
    }
}
