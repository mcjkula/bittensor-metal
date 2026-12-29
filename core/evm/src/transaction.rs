//! EVM transactions of the four types: legacy EIP-155, EIP-2930, EIP-1559 and EIP-7702.
//!
//! Their signing hashes, their signing with low-S RFC 6979 signatures, their signed encodings,
//! and the recovery of the sender of a signed transaction.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::keccak;
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::secp256k1::ecdsa::{self, Signature};
use bittensor_crypto::secp256k1::scalar::{self, Scalar};
use bittensor_crypto::wipe::SecretBytes;
use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::rlp::{self, MeasureError};
use crate::transaction::body::Body;
use crate::transaction::field::Field;
use crate::transaction::item::{
    AccessList, AccessListError, AuthorizationList, AuthorizationListError,
};
use crate::{h160, signature};

mod body;
mod field;
pub mod item;
pub mod sender;

/// Bytes of a 256-bit little-endian quantity.
pub const QUANTITY_BYTES: usize = field::MAX_FIELD_BYTES;

/// Converts a 64-bit integer into its 32-byte little-endian quantity form.
#[must_use]
pub const fn u256_from_u64(value: u64) -> [u8; QUANTITY_BYTES] {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = value.to_le_bytes();
    [
        b0, b1, b2, b3, b4, b5, b6, b7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0,
    ]
}

/// Converts a 128-bit integer into its 32-byte little-endian quantity form.
#[must_use]
pub const fn u256_from_u128(value: u128) -> [u8; QUANTITY_BYTES] {
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] =
        value.to_le_bytes();
    [
        b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0,
    ]
}

// laws: unverified -- iterates arbitrary big-endian byte slice via core::slice
/// Converts a big-endian quantity of at most 32 bytes into its 32-byte little-endian form,
/// returning `None` when the input exceeds [`QUANTITY_BYTES`].
#[must_use]
pub fn u256_from_be(big_endian: &[u8]) -> Option<[u8; QUANTITY_BYTES]> {
    if big_endian.len() > QUANTITY_BYTES {
        return None;
    }
    let mut bytes = [0_u8; QUANTITY_BYTES];
    // reason: `big_endian` holds at most `QUANTITY_BYTES` bytes, checked above.
    for (slot, byte) in bytes.iter_mut().zip(big_endian.iter().rev()) {
        *slot = *byte;
    }
    Some(bytes)
}

/// The largest recovery id a transaction carries: only the parity of y.
const MAX_RECOVERY_ID: u8 = 1;

/// The EIP-2718 type of an EIP-2930 transaction.
const EIP2930_TYPE: u8 = 0x01;

/// The EIP-2718 type of an EIP-1559 transaction.
const EIP1559_TYPE: u8 = 0x02;

/// The EIP-2718 type of an EIP-7702 transaction.
const EIP7702_TYPE: u8 = 0x04;

/// The v offset of EIP-155: v = chain id * 2 + 35 + recovery id.
const EIP155_V_OFFSET: u128 = 35;

/// Bytes of the widest legacy v: twice a `u64` plus 36 needs 66 bits.
const LEGACY_V_BYTES: usize = 9;

/// Bytes a signature adds at most to a legacy payload besides v: r and s with their prefixes.
const MAX_LEGACY_SIGNATURE_RS_BYTES: usize = 66;

/// Bytes a signature adds at most to a typed payload: y parity, r and s with their prefixes.
const MAX_TYPED_SIGNATURE_BYTES: usize = 67;

/// A legacy transaction, signed under EIP-155.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Legacy<'input> {
    /// The chain id; zero is rejected.
    pub chain_id: u64,
    /// The nonce, little-endian.
    pub nonce_le: [u8; QUANTITY_BYTES],
    /// The gas price, little-endian.
    pub gas_price_le: [u8; QUANTITY_BYTES],
    /// The gas limit, little-endian.
    pub gas_limit_le: [u8; QUANTITY_BYTES],
    /// The destination; absent for a contract creation.
    pub to: Option<[u8; h160::ADDRESS_BYTES]>,
    /// The value, little-endian.
    pub value_le: [u8; QUANTITY_BYTES],
    /// The call data.
    pub data: &'input [u8],
}

/// An EIP-2930 transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Eip2930<'input> {
    /// The chain id; zero is rejected.
    pub chain_id: u64,
    /// The nonce, little-endian.
    pub nonce_le: [u8; QUANTITY_BYTES],
    /// The gas price, little-endian.
    pub gas_price_le: [u8; QUANTITY_BYTES],
    /// The gas limit, little-endian.
    pub gas_limit_le: [u8; QUANTITY_BYTES],
    /// The destination; absent for a contract creation.
    pub to: Option<[u8; h160::ADDRESS_BYTES]>,
    /// The value, little-endian.
    pub value_le: [u8; QUANTITY_BYTES],
    /// The call data.
    pub data: &'input [u8],
    /// The canonical RLP of the access list.
    pub access_list_rlp: &'input [u8],
}

/// An EIP-1559 transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Eip1559<'input> {
    /// The chain id; zero is rejected.
    pub chain_id: u64,
    /// The nonce, little-endian.
    pub nonce_le: [u8; QUANTITY_BYTES],
    /// The priority fee per gas, little-endian.
    pub max_priority_fee_per_gas_le: [u8; QUANTITY_BYTES],
    /// The fee cap per gas, little-endian.
    pub max_fee_per_gas_le: [u8; QUANTITY_BYTES],
    /// The gas limit, little-endian.
    pub gas_limit_le: [u8; QUANTITY_BYTES],
    /// The destination; absent for a contract creation.
    pub to: Option<[u8; h160::ADDRESS_BYTES]>,
    /// The value, little-endian.
    pub value_le: [u8; QUANTITY_BYTES],
    /// The call data.
    pub data: &'input [u8],
    /// The canonical RLP of the access list.
    pub access_list_rlp: &'input [u8],
}

/// An EIP-7702 transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Eip7702<'input> {
    /// The chain id; zero is rejected.
    pub chain_id: u64,
    /// The nonce, little-endian.
    pub nonce_le: [u8; QUANTITY_BYTES],
    /// The priority fee per gas, little-endian.
    pub max_priority_fee_per_gas_le: [u8; QUANTITY_BYTES],
    /// The fee cap per gas, little-endian.
    pub max_fee_per_gas_le: [u8; QUANTITY_BYTES],
    /// The gas limit, little-endian.
    pub gas_limit_le: [u8; QUANTITY_BYTES],
    /// The destination; absent for a contract creation.
    pub to: Option<[u8; h160::ADDRESS_BYTES]>,
    /// The value, little-endian.
    pub value_le: [u8; QUANTITY_BYTES],
    /// The call data.
    pub data: &'input [u8],
    /// The canonical RLP of the access list.
    pub access_list_rlp: &'input [u8],
    /// The canonical RLP of 1 to 255 authorizations.
    pub authorization_list_rlp: &'input [u8],
}

/// One transaction of any of the four types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Transaction<'input> {
    /// A legacy transaction.
    Legacy(Legacy<'input>),
    /// An EIP-2930 transaction.
    Eip2930(Eip2930<'input>),
    /// An EIP-1559 transaction.
    Eip1559(Eip1559<'input>),
    /// An EIP-7702 transaction.
    Eip7702(Eip7702<'input>),
}

/// Reasons a transaction has no signing hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashError {
    /// The access list is rejected; the inner error says why.
    InvalidAccessList(AccessListError),
    /// The authorization list is rejected; the inner error says why.
    InvalidAuthorizationList(AuthorizationListError),
    /// The chain id is zero.
    InvalidChainId,
    /// The unsigned encoding is longer than a `usize`.
    LengthOverflow,
}

impl From<AccessListError> for HashError {
    fn from(source: AccessListError) -> Self {
        Self::InvalidAccessList(source)
    }
}

impl From<AuthorizationListError> for HashError {
    fn from(source: AuthorizationListError) -> Self {
        Self::InvalidAuthorizationList(source)
    }
}

impl fmt::Display for HashError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidAccessList(_) => "transaction access list is invalid",
            Self::InvalidAuthorizationList(_) => "transaction authorization list is invalid",
            Self::InvalidChainId => "transaction chain id is zero",
            Self::LengthOverflow => "unsigned transaction RLP encoding length exceeds usize",
        })
    }
}

impl Error for HashError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAccessList(source) => Some(source),
            Self::InvalidAuthorizationList(source) => Some(source),
            Self::InvalidChainId | Self::LengthOverflow => None,
        }
    }
}

/// Reasons a transaction is not signed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// The chain id is zero.
    InvalidChainId,
    /// The private key is zero, or not below the group order.
    InvalidPrivateKey,
    /// The transaction has no signing hash; the inner error says why.
    InvalidTransaction(HashError),
    /// The signed encoding is longer than a `usize`.
    LengthOverflow,
    /// The output is shorter than the signed encoding, and nothing is written. An empty output
    /// asks for a bound on the length without reading the private key.
    OutputTooSmall {
        /// The length of the signed encoding, or for an empty output a bound on it.
        required: usize,
    },
}

impl From<HashError> for SignError {
    fn from(source: HashError) -> Self {
        Self::InvalidTransaction(source)
    }
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidChainId => f.write_str("transaction chain id is zero"),
            Self::InvalidPrivateKey => {
                f.write_str("private key is zero or not below the group order")
            }
            Self::InvalidTransaction(_) => f.write_str("transaction cannot be hashed for signing"),
            Self::LengthOverflow => {
                f.write_str("signed transaction RLP encoding length exceeds usize")
            }
            Self::OutputTooSmall { required } => write!(
                f,
                "output buffer is smaller than the {required}-byte signed transaction encoding"
            ),
        }
    }
}

impl Error for SignError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidTransaction(source) => Some(source),
            Self::InvalidChainId
            | Self::InvalidPrivateKey
            | Self::LengthOverflow
            | Self::OutputTooSmall { required: _ } => None,
        }
    }
}

/// Reasons a signature is not attached to a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignedEncodeError {
    /// The chain id is zero.
    InvalidChainId,
    /// r or s is not below the group order; the inner error says why.
    InvalidScalar(scalar::DecodeError),
    /// The recovery id exceeds 1, r or s is zero, or s exceeds half the group order.
    InvalidSignature,
    /// The transaction has no signing hash; the inner error says why.
    InvalidTransaction(HashError),
    /// The signed encoding is longer than a `usize`.
    LengthOverflow,
    /// The output is shorter than the signed encoding, and nothing is written.
    OutputTooSmall {
        /// The length of the signed encoding.
        required: usize,
    },
}

impl From<scalar::DecodeError> for SignedEncodeError {
    // laws: unverified -- wraps foreign bittensor_crypto scalar decode error
    fn from(source: scalar::DecodeError) -> Self {
        Self::InvalidScalar(source)
    }
}

impl From<HashError> for SignedEncodeError {
    fn from(source: HashError) -> Self {
        Self::InvalidTransaction(source)
    }
}

impl fmt::Display for SignedEncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidChainId => f.write_str("transaction chain id is zero"),
            Self::InvalidScalar(_) => f.write_str("transaction signature scalar is invalid"),
            Self::InvalidSignature => {
                f.write_str("transaction signature recovery id or low-S check failed")
            }
            Self::InvalidTransaction(_) => f.write_str("transaction cannot be hashed for signing"),
            Self::LengthOverflow => {
                f.write_str("signed transaction RLP encoding length exceeds usize")
            }
            Self::OutputTooSmall { required } => write!(
                f,
                "output buffer is smaller than the {required}-byte signed transaction encoding"
            ),
        }
    }
}

impl Error for SignedEncodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidScalar(source) => Some(source),
            Self::InvalidTransaction(source) => Some(source),
            Self::InvalidChainId
            | Self::InvalidSignature
            | Self::LengthOverflow
            | Self::OutputTooSmall { required: _ } => None,
        }
    }
}

/// The wire bytes of a signature: the EIP-155 v or the y parity, r and s, all big-endian.
#[derive(Debug)]
struct WireSignature {
    /// v of a legacy transaction, or the y parity of a typed one.
    v_bytes: [u8; LEGACY_V_BYTES],
    /// r.
    r_bytes: [u8; signature::SCALAR_BYTES],
    /// s.
    s_bytes: [u8; signature::SCALAR_BYTES],
}

impl WireSignature {
    /// The wire bytes of `signature` on `body`: the EIP-155 v of `chain_id` for a legacy
    /// transaction, else the y parity; then r and s.
    fn new(body: &Body<'_>, chain_id: u64, signature: &Signature) -> Self {
        let v_bytes = match body.transaction_type() {
            None => legacy_v(chain_id, signature.recovery_id),
            Some(_) => {
                let mut parity = [0_u8; LEGACY_V_BYTES];
                let [.., last] = &mut parity;
                *last = signature.recovery_id;
                parity
            }
        };
        Self { v_bytes, r_bytes: signature.r_scalar.encode(), s_bytes: signature.s_scalar.encode() }
    }

    /// The three fields, in wire order.
    const fn fields(&self) -> [Field<'_>; body::SIGNATURE_FIELDS] {
        [
            Field::BigEndian(&self.v_bytes),
            Field::BigEndian(&self.r_bytes),
            Field::BigEndian(&self.s_bytes),
        ]
    }
}

/// Reasons a measured signed encoding is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteSignedError {
    /// The signed encoding is longer than a `usize`.
    LengthOverflow,
    /// The output is shorter than the signed encoding, and nothing is written.
    OutputTooSmall {
        /// The length of the signed encoding.
        required: usize,
    },
}

impl Transaction<'_> {
    /// The chain id.
    const fn chain_id(&self) -> u64 {
        match self {
            Self::Legacy(legacy) => legacy.chain_id,
            Self::Eip2930(eip2930) => eip2930.chain_id,
            Self::Eip1559(eip1559) => eip1559.chain_id,
            Self::Eip7702(eip7702) => eip7702.chain_id,
        }
    }

    /// Checks the lists, then returns the fields in wire order.
    // reason: kept out of line so that the 4 transaction types share 1 frame below the callers
    // rather than adding to each.
    #[inline(never)]
    fn body(&self) -> Result<Body<'_>, HashError> {
        match self {
            Self::Legacy(legacy) => Ok(legacy_body(legacy)),
            Self::Eip2930(eip2930) => {
                let access = item::access_list_or_empty(eip2930.access_list_rlp)?;
                Ok(eip2930_body(eip2930, access))
            }
            Self::Eip1559(eip1559) => {
                let access = item::access_list_or_empty(eip1559.access_list_rlp)?;
                Ok(eip1559_body(eip1559, access))
            }
            Self::Eip7702(eip7702) => {
                let access = item::access_list_or_empty(eip7702.access_list_rlp)?;
                let authorizations = item::authorization_list(eip7702.authorization_list_rlp)?;
                Ok(eip7702_body(eip7702, access, authorizations))
            }
        }
    }

    /// A bound on the signed length, from a signature whose v, r and s are as long as they can be.
    // reason: keeps the 320-byte `Body` and `Result<Body>` frames off `sign_with` callers' stack
    // while `sign_into_with` runs on Cortex-M33.
    #[inline(never)]
    fn signed_len_bound(&self) -> Result<usize, SignError> {
        let body = self.body()?;
        let common_len = body.common_len().map_err(|MeasureError::LengthOverflow| {
            SignError::InvalidTransaction(HashError::LengthOverflow)
        })?;
        let measured = match body.transaction_type() {
            None => {
                let v_len =
                    Field::BigEndian(&legacy_v(self.chain_id(), MAX_RECOVERY_ID)).encoded_len();
                body::add(common_len, v_len)
                    .and_then(|len| body::add(len, MAX_LEGACY_SIGNATURE_RS_BYTES))
                    .and_then(rlp::encoded_list_len)
            }
            Some(_) => body::add(common_len, MAX_TYPED_SIGNATURE_BYTES)
                .and_then(rlp::encoded_list_len)
                .and_then(|len| body::add(len, 1)),
        };
        measured.map_err(|MeasureError::LengthOverflow| SignError::LengthOverflow)
    }
}

// laws: unverified -- hashes transaction fields via bittensor_crypto Keccak256 and zeroize
/// The signing hash of `transaction`.
pub fn signing_hash(
    transaction: &Transaction<'_>,
) -> Result<[u8; keccak::DIGEST_256_BYTES], HashError> {
    if transaction.chain_id() == 0 {
        return Err(HashError::InvalidChainId);
    }
    let body = transaction.body()?;
    let common_len = body.common_len().map_err(hash_overflow)?;
    let mut digest = Zeroizing::new(SecretBytes::ZERO);
    body.signing_hash(common_len, digest.expose_secret_mut()).map_err(hash_overflow)?;
    Ok(*digest.expose_secret())
}

// laws: unverified -- signs transaction with bittensor_crypto key into mutable output slice
/// Signs `transaction` with `private_key` and writes the signed encoding at the front of
/// `output`; returns its length. An empty output reads nothing of the key and reports a bound.
pub fn sign(
    transaction: &Transaction<'_>,
    private_key: &PrivateKey,
    output: &mut [u8],
) -> Result<usize, SignError> {
    sign_with(transaction, private_key, output.len(), |required| output.get_mut(..required))
}

// laws: unverified -- takes caller buffer closure and signs via bittensor_crypto
/// Signs `transaction` with `private_key` into a buffer of `output_len` bytes acquired through
/// `acquire` only after signing succeeds and the exact encoded length is known.
///
/// An `output_len` of zero reads nothing of `private_key`, does not call `acquire`, and reports a
/// length bound via [`SignError::OutputTooSmall`].
pub fn sign_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    transaction: &Transaction<'_>,
    private_key: &PrivateKey,
    output_len: usize,
    acquire: F,
) -> Result<usize, SignError> {
    if output_len == 0 {
        if transaction.chain_id() == 0 {
            return Err(SignError::InvalidChainId);
        }
        let required = transaction.signed_len_bound()?;
        return Err(SignError::OutputTooSmall { required });
    }
    sign_into_with(transaction, private_key, acquire)
}

/// [`sign_with`] for a nonempty output.
// reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode; and apart from `sign_with`, so that a bound query does not carry
// the frame of a signer.
#[inline(never)]
fn sign_into_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    transaction: &Transaction<'_>,
    private_key: &PrivateKey,
    acquire: F,
) -> Result<usize, SignError> {
    // Declared first, the guard is dropped last: the scalar and the hash are wiped where they
    // lie before the timing mode is restored.
    let _timing_guard = DataIndependentTiming::enable();
    let decoded = h160::private_scalar(private_key);
    let Ok(scalar) = &decoded else { return Err(SignError::InvalidPrivateKey) };
    if transaction.chain_id() == 0 {
        return Err(SignError::InvalidChainId);
    }
    let body = transaction.body()?;
    let common_len = body
        .common_len()
        .map_err(|failure| SignError::InvalidTransaction(hash_overflow(failure)))?;
    let mut digest = Zeroizing::new(SecretBytes::ZERO);
    body.signing_hash(common_len, digest.expose_secret_mut())
        .map_err(|failure| SignError::InvalidTransaction(hash_overflow(failure)))?;
    let signature = ecdsa::sign(scalar, digest.expose_secret(), MAX_RECOVERY_ID)
        .map_err(|ecdsa::SignError::InvalidPrivateKey| SignError::InvalidPrivateKey)?;
    write_signed_with(&body, common_len, transaction.chain_id(), &signature, acquire)
        .map_err(sign_write_error)
}

// laws: unverified -- splits signature slice, validates scalars, and writes mutable output
/// Attaches the recoverable signature `encoded_signature` (r, s, then a recovery id of 0 or 1)
/// to `transaction` and writes the signed encoding at the front of `output`; returns its length.
pub fn signed_encode(
    transaction: &Transaction<'_>,
    encoded_signature: &[u8; ecdsa::SIGNATURE_BYTES],
    output: &mut [u8],
) -> Result<usize, SignedEncodeError> {
    if transaction.chain_id() == 0 {
        return Err(SignedEncodeError::InvalidChainId);
    }
    let signature = recoverable_signature(encoded_signature)?;
    let body = transaction.body()?;
    let common_len = body
        .common_len()
        .map_err(|failure| SignedEncodeError::InvalidTransaction(hash_overflow(failure)))?;
    write_signed_with(&body, common_len, transaction.chain_id(), &signature, |required| {
        output.get_mut(..required)
    })
    .map_err(signed_encode_write_error)
}

/// Writes the signed encoding of `body`, whose unsigned fields hold `common_len` bytes, with
/// `signature` under `chain_id`, into the slice `acquire` returns for its exact length.
// reason: kept out of line so that the wire signature is not in the frame of a signer while it
// signs: on Cortex-M33 the legacy sign peaked at 3,824 bytes of stack with it inline.
#[inline(never)]
fn write_signed_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    body: &Body<'_>,
    common_len: usize,
    chain_id: u64,
    signature: &Signature,
    acquire: F,
) -> Result<usize, WriteSignedError> {
    let wire = WireSignature::new(body, chain_id, signature);
    let fields = wire.fields();
    let (required, payload_len) = body
        .signed_len(common_len, &fields)
        .map_err(|MeasureError::LengthOverflow| WriteSignedError::LengthOverflow)?;
    let Some(buffer) = acquire(required) else {
        return Err(WriteSignedError::OutputTooSmall { required });
    };
    let Some((encoded, _)) = buffer.split_at_mut_checked(required) else {
        return Err(WriteSignedError::OutputTooSmall { required });
    };
    // `signed_len` measured these fields, so the write fits; the error keeps the path
    // panic-free where the optimizer cannot see that.
    body.write_signed(payload_len, &fields, encoded)
        .ok_or(WriteSignedError::OutputTooSmall { required })?;
    Ok(required)
}

/// The signature `encoded`: a recovery id of 0 or 1, and canonical nonzero r and low s.
fn recoverable_signature(
    encoded: &[u8; ecdsa::SIGNATURE_BYTES],
) -> Result<Signature, SignedEncodeError> {
    let (r_bytes, s_bytes, recovery_id) = signature::split(encoded);
    if recovery_id > MAX_RECOVERY_ID {
        return Err(SignedEncodeError::InvalidSignature);
    }
    let r_scalar = Scalar::decode(r_bytes)?;
    let s_scalar = Scalar::decode(s_bytes)?;
    if r_scalar.is_zero() || s_scalar.is_zero() || !s_scalar.is_low_s() {
        return Err(SignedEncodeError::InvalidSignature);
    }
    Ok(Signature { r_scalar, s_scalar, recovery_id })
}

/// The nine big-endian bytes of the EIP-155 v of `chain_id` and `recovery_id`.
fn legacy_v(chain_id: u64, recovery_id: u8) -> [u8; LEGACY_V_BYTES] {
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "twice a u64 plus 36 needs 66 bits, far below the 128 of the type"
    )]
    let v_value = u128::from(chain_id) * 2 + EIP155_V_OFFSET + u128::from(recovery_id);
    let mut bytes = [0_u8; LEGACY_V_BYTES];
    // reason: v fits the last LEGACY_V_BYTES of its 16 big-endian bytes.
    for (slot, byte) in bytes.iter_mut().rev().zip(v_value.to_be_bytes().iter().rev()) {
        *slot = *byte;
    }
    bytes
}

/// The fields of a legacy transaction.
fn legacy_body<'transaction>(legacy: &'transaction Legacy<'_>) -> Body<'transaction> {
    let fields = [
        Field::Quantity(&legacy.nonce_le),
        Field::Quantity(&legacy.gas_price_le),
        Field::Quantity(&legacy.gas_limit_le),
        Field::Address(legacy.to.as_ref()),
        Field::Quantity(&legacy.value_le),
    ];
    Body::new(None, &fields, legacy.data, &[&[], &[]], Some(legacy.chain_id))
}

/// The fields of an EIP-2930 transaction.
fn eip2930_body<'transaction>(
    eip2930: &'transaction Eip2930<'_>,
    access: AccessList<'transaction>,
) -> Body<'transaction> {
    let fields = [
        Field::Integer(eip2930.chain_id),
        Field::Quantity(&eip2930.nonce_le),
        Field::Quantity(&eip2930.gas_price_le),
        Field::Quantity(&eip2930.gas_limit_le),
        Field::Address(eip2930.to.as_ref()),
        Field::Quantity(&eip2930.value_le),
    ];
    Body::new(Some(EIP2930_TYPE), &fields, eip2930.data, &[access.as_bytes(), &[]], None)
}

/// The fields of an EIP-1559 transaction.
fn eip1559_body<'transaction>(
    eip1559: &'transaction Eip1559<'_>,
    access: AccessList<'transaction>,
) -> Body<'transaction> {
    let fields = [
        Field::Integer(eip1559.chain_id),
        Field::Quantity(&eip1559.nonce_le),
        Field::Quantity(&eip1559.max_priority_fee_per_gas_le),
        Field::Quantity(&eip1559.max_fee_per_gas_le),
        Field::Quantity(&eip1559.gas_limit_le),
        Field::Address(eip1559.to.as_ref()),
        Field::Quantity(&eip1559.value_le),
    ];
    Body::new(Some(EIP1559_TYPE), &fields, eip1559.data, &[access.as_bytes(), &[]], None)
}

/// The fields of an EIP-7702 transaction.
fn eip7702_body<'transaction>(
    eip7702: &'transaction Eip7702<'_>,
    access: AccessList<'transaction>,
    authorizations: AuthorizationList<'transaction>,
) -> Body<'transaction> {
    let fields = [
        Field::Integer(eip7702.chain_id),
        Field::Quantity(&eip7702.nonce_le),
        Field::Quantity(&eip7702.max_priority_fee_per_gas_le),
        Field::Quantity(&eip7702.max_fee_per_gas_le),
        Field::Quantity(&eip7702.gas_limit_le),
        Field::Address(eip7702.to.as_ref()),
        Field::Quantity(&eip7702.value_le),
    ];
    let lists = [access.as_bytes(), authorizations.as_bytes()];
    Body::new(Some(EIP7702_TYPE), &fields, eip7702.data, &lists, None)
}

/// The sign error of a signed encoding that is not written.
const fn sign_write_error(failure: WriteSignedError) -> SignError {
    match failure {
        WriteSignedError::LengthOverflow => SignError::LengthOverflow,
        WriteSignedError::OutputTooSmall { required } => SignError::OutputTooSmall { required },
    }
}

/// The signed-encode error of a signed encoding that is not written.
const fn signed_encode_write_error(failure: WriteSignedError) -> SignedEncodeError {
    match failure {
        WriteSignedError::LengthOverflow => SignedEncodeError::LengthOverflow,
        WriteSignedError::OutputTooSmall { required } => {
            SignedEncodeError::OutputTooSmall { required }
        }
    }
}

/// The hash error of an unsigned encoding longer than a `usize`.
const fn hash_overflow(failure: MeasureError) -> HashError {
    match failure {
        MeasureError::LengthOverflow => HashError::LengthOverflow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Canonical RLP of a single-entry EIP-7702 authorization list with wildcard `chain_id == 0`:
    /// `[[0, address(20 zero bytes), 0, 0, 1, 1]]`.
    const WILDCARD_AUTH_LIST: [u8; 28] = [
        0xDB, // outer list (27 bytes)
        0xDA, // inner list (26 bytes)
        0x80, // chain_id = 0 (wildcard)
        0x94, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,    // address
        0x80, // nonce = 0
        0x80, // y_parity = 0
        0x01, // r = 1
        0x01, // s = 1
    ];

    #[test]
    fn signing_hash_rejects_zero_chain_id_for_every_transaction_type() {
        let zero = [0_u8; QUANTITY_BYTES];
        let empty_list = [0xC0_u8];
        let cases = [
            Transaction::Legacy(Legacy {
                chain_id: 0,
                nonce_le: zero,
                gas_price_le: zero,
                gas_limit_le: zero,
                to: None,
                value_le: zero,
                data: &[],
            }),
            Transaction::Eip2930(Eip2930 {
                chain_id: 0,
                nonce_le: zero,
                gas_price_le: zero,
                gas_limit_le: zero,
                to: None,
                value_le: zero,
                data: &[],
                access_list_rlp: &empty_list,
            }),
            Transaction::Eip1559(Eip1559 {
                chain_id: 0,
                nonce_le: zero,
                max_priority_fee_per_gas_le: zero,
                max_fee_per_gas_le: zero,
                gas_limit_le: zero,
                to: None,
                value_le: zero,
                data: &[],
                access_list_rlp: &empty_list,
            }),
            Transaction::Eip7702(Eip7702 {
                chain_id: 0,
                nonce_le: zero,
                max_priority_fee_per_gas_le: zero,
                max_fee_per_gas_le: zero,
                gas_limit_le: zero,
                to: None,
                value_le: zero,
                data: &[],
                access_list_rlp: &empty_list,
                authorization_list_rlp: &WILDCARD_AUTH_LIST,
            }),
        ];
        for tx in &cases {
            assert_eq!(signing_hash(tx), Err(HashError::InvalidChainId));
        }

        // Nonzero transaction chain_id with wildcard authorization chain_id == 0 succeeds.
        let valid_7702 = Transaction::Eip7702(Eip7702 {
            chain_id: 1,
            nonce_le: zero,
            max_priority_fee_per_gas_le: zero,
            max_fee_per_gas_le: zero,
            gas_limit_le: zero,
            to: None,
            value_le: zero,
            data: &[],
            access_list_rlp: &empty_list,
            authorization_list_rlp: &WILDCARD_AUTH_LIST,
        });
        let _: [u8; keccak::DIGEST_256_BYTES] = signing_hash(&valid_7702).unwrap();
    }
}
