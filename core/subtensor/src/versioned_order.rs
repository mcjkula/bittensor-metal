//! Subtensor's `pallet_limit_orders::VersionedOrder` under the proof of its type.
//!
//! An [`Order`] holds the fields a signer authorizes, writes the signing payload in raw, wrapped
//! or readable form, and encodes the `MultiSignature` of a signature that verifies over it.

use core::error::Error;
use core::fmt;
use core::mem::offset_of;

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::keccak::{self, Shake256};
use bittensor_crypto::{ed25519, hash, sr25519, wipe};
use bittensor_metadata::cursor::CursorError;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::verify::LeafView;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_runtime::extrinsic;

mod decode;
mod readable;

/// Bytes of the `MultiSignature` of an ed25519 or sr25519 signature: the variant and the
/// signature.
pub const MULTISIGNATURE_BYTES: usize = 1 + ed25519::SIGNATURE_BYTES;

/// Bytes of the longest readable payload signed whole; a longer one is signed by its hash.
pub const MAX_LEDGER_SIGN_BYTES: usize = 256;

/// Bytes of an authorized order's BLAKE2b-256 bookkeeping identifier.
pub const ORDER_ID_BYTES: usize = hash::BLAKE2_256_BYTES;

/// Bytes of an authorized order's SHAKE256 approval commitment.
pub const APPROVAL_COMMITMENT_BYTES: usize = keccak::DIGEST_512_BYTES;

/// Domain prefix of an authorized order's BLAKE2b-256 identifier.
const ORDER_ID_DOMAIN: &[u8] = b"bittensor/ms/v2/order-id";

/// Domain prefix of an authorized order's SHAKE256 approval commitment.
const ORDER_APPROVAL_DOMAIN: &[u8] = b"bittensor/ms/v2/order-approval";

/// Variant index of `VersionedOrder::Authorized`.
const AUTHORIZED_VARIANT_INDEX: u8 = 2;

/// Byte offset of `terms` inside `VersionedOrder::Authorized`: 1-byte variant index + 8-byte nonce.
const AUTHORIZED_TERMS_OFFSET: u32 = 9;

/// Byte offset of `signer` inside `VersionedOrder::Authorized`: `terms` + 1-byte `OrderTerms` tag.
const AUTHORIZED_SIGNER_OFFSET: u32 = AUTHORIZED_TERMS_OFFSET + 1;

/// The text before a wrapped or readable payload.
const BYTES_OPEN: &[u8] = b"<Bytes>";

/// The text after a wrapped or readable payload.
const BYTES_CLOSE: &[u8] = b"</Bytes>";

/// Bytes of a wrapped payload: the hash of the order between the two texts.
const WRAPPED_PAYLOAD_BYTES: usize = BYTES_OPEN.len() + hash::BLAKE2_256_BYTES + BYTES_CLOSE.len();

/// Bytes of an `AccountId32`.
const ACCOUNT_BYTES: usize = 32;

/// How the signer signs an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SigningForm {
    /// The order's encoding.
    Raw,
    /// The hash of the encoding between `<Bytes>` and `</Bytes>`.
    Wrapped,
    /// The order as text between `<Bytes>` and `</Bytes>`, or its hash when longer than
    /// [`MAX_LEDGER_SIGN_BYTES`].
    Readable,
}

/// Why a value is not an order the signer may sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    /// The order's value cannot be walked.
    Cursor(CursorError),
    /// A field holds a value Subtensor rejects.
    Malformed,
    /// The proof is not of `node-subtensor`, or a field's encoding does not match its type.
    MetadataMismatch,
    /// The order is for the root subnet.
    RootNetUidNotAllowed,
    /// A type of the order is not the type Subtensor declares.
    Schema(SchemaError),
    /// The order's signer is not the expected signer.
    SignerMismatch,
    /// The order variant is not supported for this operation.
    UnsupportedVariant,
}

impl From<CursorError> for OrderError {
    // laws: unverified -- wraps foreign bittensor_metadata cursor error type
    fn from(source: CursorError) -> Self {
        Self::Cursor(source)
    }
}

impl From<SchemaError> for OrderError {
    // laws: unverified -- wraps foreign bittensor_metadata schema error type
    fn from(source: SchemaError) -> Self {
        Self::Schema(source)
    }
}

impl fmt::Display for OrderError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Cursor(_) => "versioned order value cursor failed",
            Self::Malformed => "versioned order field value is malformed",
            Self::MetadataMismatch => "versioned order metadata does not match node-subtensor",
            Self::RootNetUidNotAllowed => "versioned order targets the forbidden root subnet",
            Self::Schema(_) => "versioned order type schema does not match Subtensor",
            Self::SignerMismatch => "versioned order signer does not match expected signer",
            Self::UnsupportedVariant => "versioned order variant is not supported",
        })
    }
}

impl Error for OrderError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Cursor(source) => Some(source),
            Self::Schema(source) => Some(source),
            Self::Malformed
            | Self::MetadataMismatch
            | Self::RootNetUidNotAllowed
            | Self::SignerMismatch
            | Self::UnsupportedVariant => None,
        }
    }
}

/// Why a signing payload or message is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadError {
    /// The order record does not describe the value.
    InvalidOrder,
    /// A readable field has no text.
    MetadataMismatch,
    /// The output is shorter than the payload or message.
    OutputTooSmall,
}

impl fmt::Display for PayloadError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidOrder => "order record does not match the encoded value",
            Self::MetadataMismatch => "readable order field cannot be formatted",
            Self::OutputTooSmall => "output buffer is shorter than the signing payload",
        })
    }
}

impl Error for PayloadError {}

/// Why a signature is not encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureError {
    /// The signature or the signer is not an encoding of its scheme.
    CryptoMalformed,
    /// The signature does not verify over the signing message.
    InvalidSignature,
    /// The signing message is not written.
    Payload(PayloadError),
}

impl From<PayloadError> for SignatureError {
    fn from(source: PayloadError) -> Self {
        Self::Payload(source)
    }
}

impl fmt::Display for SignatureError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::CryptoMalformed => "signature or signer encoding is malformed",
            Self::InvalidSignature => "signature does not verify over the order message",
            Self::Payload(_) => "order signing message could not be produced",
        })
    }
}

impl Error for SignatureError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Payload(source) => Some(source),
            Self::CryptoMalformed | Self::InvalidSignature => None,
        }
    }
}

/// An order a signer may sign, as integers: offsets into the order's encoding, the numbers it
/// holds and one byte per choice. A caller may keep it in its own memory; every use checks it
/// against the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct Order {
    /// The fixed amount.
    amount: u64,
    /// The limit or trigger price.
    limit_price: u64,
    /// The block after which the order lapses.
    expiry: u64,
    /// The chain the order is for.
    chain_id: u64,
    /// Bytes of the signing payload.
    payload_len: u32,
    /// The relayer fee, in parts per billion.
    fee_rate: u32,
    /// The largest slippage, in parts per billion.
    max_slippage: u32,
    /// The share of the linked order's output, in parts per billion.
    linked_share: u32,
    /// Offset of the signer.
    signer: u32,
    /// Offset of the hotkey.
    hotkey: u32,
    /// Offset of the fee recipient.
    fee_recipient: u32,
    /// Offset of the linked order's hash.
    provider: u32,
    /// Offset of the first relayer.
    relayers: u32,
    /// The subnet.
    netuid: u16,
    /// Number of relayers.
    relayer_count: u16,
    /// The signing form: 0 raw, 1 wrapped, 2 readable.
    form: u8,
    /// The order type: 0 limit buy, 1 take-profit, 2 stop-loss.
    order_type: u8,
    /// One when the amount is a share of a linked order.
    linked: u8,
    /// One when the order names relayers.
    has_relayers: u8,
    /// One when the order bounds slippage.
    has_max_slippage: u8,
    /// One when partial fills are enabled.
    partial_fills: u8,
    /// The order version, 1 or 2.
    version: u8,
    /// One when a V2 order has a linked order.
    has_linked_order: u8,
}

const _: () = assert!(
    offset_of!(Order, has_linked_order) + size_of::<u8>() == size_of::<Order>()
        && align_of::<Order>() == align_of::<u64>(),
    "an order record ends at its last field, so the memory that holds one holds no padding",
);

/// An account-approved `VersionedOrder::Authorized` validated under its type proof.
///
/// Detached signing is not supported for authorized orders; callers derive the 32-byte
/// `order_id` and 64-byte `approval_commitment` that `LimitOrders::authorize_order` records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct AuthorizedOrder {
    /// The authorization nonce.
    nonce: u64,
    /// Offset of the signer account in the encoded `VersionedOrder::Authorized`.
    signer: u32,
    /// Offset of the inner `OrderTerms` encoding in the encoded `VersionedOrder::Authorized`.
    terms_start: u32,
    /// Bytes of the inner `OrderTerms` encoding.
    terms_len: u32,
    /// The subnet of the inner order.
    netuid: u16,
    /// The inner order version, 1 or 2.
    terms_version: u8,
    /// Explicit zero padding so the memory holding a record holds no indeterminate bytes.
    reserved: u8,
}

const _: () = assert!(
    offset_of!(AuthorizedOrder, reserved) + size_of::<u8>() == size_of::<AuthorizedOrder>()
        && align_of::<AuthorizedOrder>() == align_of::<u64>(),
    "an authorized order record ends at its last field, so the memory that holds one holds no padding",
);

/// What the order is told to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OrderType {
    /// Buy at or below the limit price.
    LimitBuy,
    /// Sell once the price reaches the trigger from below.
    TakeProfit,
    /// Sell once the price falls to the trigger.
    StopLoss,
}

/// The amount of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Amount<'bytes> {
    /// A fixed amount.
    Fixed(u64),
    /// A share of the output of a linked order.
    Linked {
        /// The hash of the linked order.
        provider: &'bytes [u8; hash::BLAKE2_256_BYTES],
        /// The share, in parts per billion.
        share: u32,
    },
}

/// The fields of an order, read from its encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fields<'bytes> {
    /// The signer.
    signer: &'bytes [u8; ACCOUNT_BYTES],
    /// The hotkey.
    hotkey: &'bytes [u8; ACCOUNT_BYTES],
    /// The subnet.
    netuid: u16,
    /// The order type.
    order_type: OrderType,
    /// The amount.
    amount: Amount<'bytes>,
    /// The limit or trigger price.
    limit_price: u64,
    /// The block after which the order lapses.
    expiry: u64,
    /// The relayer fee.
    fee_rate: u32,
    /// Who receives the fee.
    fee_recipient: &'bytes [u8; ACCOUNT_BYTES],
    /// The relayers, one account after another, when the order names them.
    relayers: Option<&'bytes [u8]>,
    /// The largest slippage, when bounded.
    max_slippage: Option<u32>,
    /// The chain the order is for.
    chain_id: u64,
    /// Whether partial fills are enabled.
    partial_fills: bool,
    /// Whether a V2 order has a linked order; `None` for V1.
    has_linked_order: Option<bool>,
}

impl SigningForm {
    /// Returns the form a header byte names, or `None` for any other byte.
    #[must_use]
    pub const fn try_from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Raw),
            1 => Some(Self::Wrapped),
            2 => Some(Self::Readable),
            _ => None,
        }
    }

    /// Returns the header byte of the form.
    #[must_use]
    pub const fn byte(self) -> u8 {
        match self {
            Self::Raw => 0,
            Self::Wrapped => 1,
            Self::Readable => 2,
        }
    }
}

impl OrderType {
    /// The type a byte names.
    const fn try_from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::LimitBuy),
            1 => Some(Self::TakeProfit),
            2 => Some(Self::StopLoss),
            _ => None,
        }
    }

    /// The byte of the type.
    const fn byte(self) -> u8 {
        match self {
            Self::LimitBuy => 0,
            Self::TakeProfit => 1,
            Self::StopLoss => 2,
        }
    }
}

impl Order {
    // laws: unverified -- validates foreign bittensor_metadata ProofValueCursor order encoding
    /// Checks that `value` is a `VersionedOrder` of `node-subtensor`, for a subnet other than
    /// the root, signed by `expected_signer`, and measures its payload in `form`.
    pub fn try_new(
        value: &ProofValueCursor<'_>,
        expected_signer: &[u8; ACCOUNT_BYTES],
        form: SigningForm,
    ) -> Result<Self, OrderError> {
        let view = value.view();
        let leaf = view.leaf_view();
        Self::new_from_parts(
            &leaf,
            value.root_type_id(),
            value.encoded(),
            view.info().spec_name,
            view.info().base58_prefix,
            expected_signer,
            form,
        )
    }

    // laws: unverified -- decodes and checks foreign bittensor_metadata LeafView order schema
    /// Checks that `encoded` of `root_type_id` under `view` is a `VersionedOrder` of
    /// `node-subtensor`, for a subnet other than the root, signed by `expected_signer`, and
    /// measures its payload in `form`.
    pub fn new_from_parts(
        view: &LeafView<'_>,
        root_type_id: TypeId,
        encoded: &[u8],
        spec_name: &[u8],
        base58_prefix: u16,
        expected_signer: &[u8; ACCOUNT_BYTES],
        form: SigningForm,
    ) -> Result<Self, OrderError> {
        if spec_name != b"node-subtensor" {
            return Err(OrderError::MetadataMismatch);
        }
        schema::require_path(view, root_type_id, &[b"pallet_limit_orders", b"VersionedOrder"])
            .map_err(OrderError::Schema)?;
        let fields = decode::fields(view, root_type_id, encoded)?;
        if fields.netuid == 0 {
            return Err(OrderError::RootNetUidNotAllowed);
        }
        if fields.signer != expected_signer {
            return Err(OrderError::SignerMismatch);
        }
        let payload_len = match form {
            SigningForm::Raw => encoded.len(),
            SigningForm::Wrapped => WRAPPED_PAYLOAD_BYTES,
            SigningForm::Readable => {
                readable::byte_len(&fields, base58_prefix).map_err(unmeasured)?
            }
        };
        record(encoded, &fields, form, payload_len).ok_or(OrderError::MetadataMismatch)
    }

    /// Returns the byte of the signing form the record holds, as stored.
    #[must_use]
    pub const fn form_byte(&self) -> u8 {
        self.form
    }

    /// Returns the bytes of the signing payload the record holds.
    #[must_use]
    pub fn payload_len(&self) -> usize {
        u32_to_usize(self.payload_len)
    }

    /// Returns the bytes of the signing message: the payload, or the hash of a readable payload
    /// longer than [`MAX_LEDGER_SIGN_BYTES`].
    #[must_use]
    pub fn message_len(&self) -> usize {
        if self.form == SigningForm::Readable.byte() && self.payload_len() > MAX_LEDGER_SIGN_BYTES {
            hash::BLAKE2_256_BYTES
        } else {
            self.payload_len()
        }
    }

    // laws: unverified -- writes signing payload from foreign bittensor_metadata ProofValueCursor
    /// Writes the signing payload of the order `value` holds to the start of `output`.
    pub fn signing_payload(
        &self,
        value: &ProofValueCursor<'_>,
        output: &mut [u8],
    ) -> Result<(), PayloadError> {
        self.signing_payload_bytes(value.encoded(), value.view().info().base58_prefix, output)
    }

    // laws: unverified -- slices output range and formats or hashes encoded order bytes
    /// Writes the signing payload of the order `encoded` with `base58_prefix` to the start of
    /// `output`.
    pub fn signing_payload_bytes(
        &self,
        encoded: &[u8],
        base58_prefix: u16,
        output: &mut [u8],
    ) -> Result<(), PayloadError> {
        let form = SigningForm::try_from_byte(self.form).ok_or(PayloadError::InvalidOrder)?;
        let required = self.payload_len();
        let Some(room) = output.get_mut(..required) else {
            return Err(PayloadError::OutputTooSmall);
        };
        match form {
            SigningForm::Raw => copy(encoded, room),
            SigningForm::Wrapped => wrap(encoded, room),
            SigningForm::Readable => self.write_readable_payload(encoded, base58_prefix, room),
        }
    }

    // laws: unverified -- writes signing message from foreign bittensor_metadata ProofValueCursor
    /// Writes the signing message of the order `value` holds to the start of `output`: the
    /// payload, or the hash of a readable payload longer than [`MAX_LEDGER_SIGN_BYTES`].
    pub fn signing_message(
        &self,
        value: &ProofValueCursor<'_>,
        output: &mut [u8],
    ) -> Result<(), PayloadError> {
        self.signing_message_bytes(value.encoded(), value.view().info().base58_prefix, output)
    }

    // laws: unverified -- writes or hashes signing message through slice range access
    /// Writes the signing message of the order `encoded` with `base58_prefix` to the start of
    /// `output`.
    pub fn signing_message_bytes(
        &self,
        encoded: &[u8],
        base58_prefix: u16,
        output: &mut [u8],
    ) -> Result<(), PayloadError> {
        if self.message_len() == self.payload_len() {
            return self.signing_payload_bytes(encoded, base58_prefix, output);
        }
        let Some(digest) = output.first_chunk_mut::<{ hash::BLAKE2_256_BYTES }>() else {
            return Err(PayloadError::OutputTooSmall);
        };
        self.hash_readable_message(encoded, base58_prefix, digest)
    }

    // laws: unverified -- verifies Ed25519 signature over foreign ProofValueCursor order message
    /// Returns the `MultiSignature` of `signature` once it verifies under the signer over the
    /// signing message of the order `value` holds.
    pub fn multi_signature_ed25519(
        &self,
        value: &ProofValueCursor<'_>,
        signature: &ed25519::Signature,
    ) -> Result<[u8; MULTISIGNATURE_BYTES], SignatureError> {
        self.multi_signature_ed25519_bytes(
            value.encoded(),
            value.view().info().base58_prefix,
            signature,
        )
    }

    // laws: unverified -- verifies foreign bittensor_crypto Ed25519 signature over order message
    /// Returns the `MultiSignature` of `signature` once it verifies under the signer over the
    /// signing message of `encoded` with `base58_prefix`.
    pub fn multi_signature_ed25519_bytes(
        &self,
        encoded: &[u8],
        base58_prefix: u16,
        signature: &ed25519::Signature,
    ) -> Result<[u8; MULTISIGNATURE_BYTES], SignatureError> {
        let signer =
            ed25519::PublicKey { bytes: *self.signer(encoded).map_err(SignatureError::Payload)? };
        let mut storage = [0_u8; MAX_LEDGER_SIGN_BYTES];
        let verified = match self.verification_message(encoded, base58_prefix, &mut storage) {
            Ok(message) => ed25519::verify(signature, &signer, message),
            Err(failure) => {
                wipe::bytes(&mut storage);
                return Err(SignatureError::Payload(failure));
            }
        };
        wipe::bytes(&mut storage);
        match verified {
            Ok(true) => Ok(multi_signature(0, &signature.bytes)),
            Ok(false) => Err(SignatureError::InvalidSignature),
            Err(_) => Err(SignatureError::CryptoMalformed),
        }
    }

    // laws: unverified -- verifies sr25519 signature over foreign ProofValueCursor order message
    /// As [`Self::multi_signature_ed25519`], for an sr25519 signature in the `substrate`
    /// context.
    pub fn multi_signature_sr25519(
        &self,
        value: &ProofValueCursor<'_>,
        signature: &sr25519::Signature,
    ) -> Result<[u8; MULTISIGNATURE_BYTES], SignatureError> {
        self.multi_signature_sr25519_bytes(
            value.encoded(),
            value.view().info().base58_prefix,
            signature,
        )
    }

    // laws: unverified -- verifies foreign bittensor_crypto sr25519 signature over order message
    /// As [`Self::multi_signature_ed25519_bytes`], for an sr25519 signature in the `substrate`
    /// context.
    pub fn multi_signature_sr25519_bytes(
        &self,
        encoded: &[u8],
        base58_prefix: u16,
        signature: &sr25519::Signature,
    ) -> Result<[u8; MULTISIGNATURE_BYTES], SignatureError> {
        let signer =
            sr25519::PublicKey { bytes: *self.signer(encoded).map_err(SignatureError::Payload)? };
        let mut storage = [0_u8; MAX_LEDGER_SIGN_BYTES];
        let verified = match self.verification_message(encoded, base58_prefix, &mut storage) {
            Ok(message) => sr25519::verify(
                signature,
                &signer,
                &sr25519::SignInput { context: extrinsic::SUBSTRATE, message },
            ),
            Err(failure) => {
                wipe::bytes(&mut storage);
                return Err(SignatureError::Payload(failure));
            }
        };
        wipe::bytes(&mut storage);
        match verified {
            Ok(true) => Ok(multi_signature(1, &signature.bytes)),
            Ok(false) => Err(SignatureError::InvalidSignature),
            Err(_) => Err(SignatureError::CryptoMalformed),
        }
    }

    /// Writes a readable signing payload out of line so `Fields` stays off Raw/Wrapped frames.
    // reason: keeps the 72-byte Fields struct out of Raw/Wrapped signing payload frames on
    // Cortex-M33 (PR2).
    #[inline(never)]
    fn write_readable_payload(
        &self,
        encoded: &[u8],
        base58_prefix: u16,
        room: &mut [u8],
    ) -> Result<(), PayloadError> {
        let fields = self.fields(encoded)?;
        if readable::byte_len(&fields, base58_prefix)? != room.len() {
            return Err(PayloadError::InvalidOrder);
        }
        readable::write(&fields, base58_prefix, room)
    }

    /// Hashes a readable signing payload longer than [`MAX_LEDGER_SIGN_BYTES`] out of line.
    // reason: keeps the ~200-byte Blake2b state and 72-byte Fields struct off short signing
    // message frames on Cortex-M33 (PR2).
    #[inline(never)]
    fn hash_readable_message(
        &self,
        encoded: &[u8],
        base58_prefix: u16,
        digest: &mut [u8; hash::BLAKE2_256_BYTES],
    ) -> Result<(), PayloadError> {
        let fields = self.fields(encoded)?;
        let mut state = Blake2b::<{ hash::BLAKE2_256_BYTES }>::EMPTY;
        if readable::hash(&fields, base58_prefix, &mut state)? != self.payload_len() {
            return Err(PayloadError::InvalidOrder);
        }
        state.finalize_public(digest);
        Ok(())
    }

    /// Returns the message a signature verifies over: the encoding of a raw order, else the
    /// signing message written to `storage`.
    fn verification_message<'output>(
        &self,
        encoded: &'output [u8],
        base58_prefix: u16,
        storage: &'output mut [u8; MAX_LEDGER_SIGN_BYTES],
    ) -> Result<&'output [u8], PayloadError> {
        if self.form == SigningForm::Raw.byte() {
            if self.payload_len() != encoded.len() {
                return Err(PayloadError::InvalidOrder);
            }
            return Ok(encoded);
        }
        self.signing_message_bytes(encoded, base58_prefix, storage)?;
        storage.get(..self.message_len()).ok_or(PayloadError::InvalidOrder)
    }

    /// Returns the signer the record names in `encoded`.
    fn signer<'bytes>(
        &self,
        encoded: &'bytes [u8],
    ) -> Result<&'bytes [u8; ACCOUNT_BYTES], PayloadError> {
        account_at(encoded, self.signer)
    }

    /// Rebuilds the fields the record names in `encoded`.
    fn fields<'bytes>(&self, encoded: &'bytes [u8]) -> Result<Fields<'bytes>, PayloadError> {
        let order_type =
            OrderType::try_from_byte(self.order_type).ok_or(PayloadError::InvalidOrder)?;
        let amount = match self.linked {
            0 => Amount::Fixed(self.amount),
            1 => Amount::Linked {
                provider: account_at(encoded, self.provider)?,
                share: self.linked_share,
            },
            _ => return Err(PayloadError::InvalidOrder),
        };
        let relayers = match self.has_relayers {
            0 => None,
            1 => {
                let start = u32_to_usize(self.relayers);
                let len = usize::from(self.relayer_count).saturating_mul(ACCOUNT_BYTES);
                let end = start.checked_add(len).ok_or(PayloadError::InvalidOrder)?;
                Some(encoded.get(start..end).ok_or(PayloadError::InvalidOrder)?)
            }
            _ => return Err(PayloadError::InvalidOrder),
        };
        Ok(Fields {
            signer: account_at(encoded, self.signer)?,
            hotkey: account_at(encoded, self.hotkey)?,
            netuid: self.netuid,
            order_type,
            amount,
            limit_price: self.limit_price,
            expiry: self.expiry,
            fee_rate: self.fee_rate,
            fee_recipient: account_at(encoded, self.fee_recipient)?,
            relayers,
            max_slippage: optional(self.has_max_slippage, self.max_slippage)?,
            chain_id: self.chain_id,
            partial_fills: flag(self.partial_fills)?,
            has_linked_order: match self.version {
                1 => None,
                2 => Some(flag(self.has_linked_order)?),
                _ => return Err(PayloadError::InvalidOrder),
            },
        })
    }
}

impl AuthorizedOrder {
    // laws: unverified -- validates foreign bittensor_metadata ProofValueCursor authorized order
    /// Checks that `value` is a `VersionedOrder::Authorized` of `node-subtensor`, for a subnet
    /// other than the root, owned by `expected_signer`.
    pub fn try_new(
        value: &ProofValueCursor<'_>,
        expected_signer: &[u8; ACCOUNT_BYTES],
    ) -> Result<Self, OrderError> {
        let view = value.view();
        let leaf = view.leaf_view();
        Self::new_from_parts(
            &leaf,
            value.root_type_id(),
            value.encoded(),
            view.info().spec_name,
            expected_signer,
        )
    }

    // laws: unverified -- decodes and checks foreign bittensor_metadata LeafView authorized order
    /// Checks that `encoded` of `root_type_id` under `view` is a `VersionedOrder::Authorized` of
    /// `node-subtensor`, for a subnet other than the root, owned by `expected_signer`.
    pub fn new_from_parts(
        view: &LeafView<'_>,
        root_type_id: TypeId,
        encoded: &[u8],
        spec_name: &[u8],
        expected_signer: &[u8; ACCOUNT_BYTES],
    ) -> Result<Self, OrderError> {
        if spec_name != b"node-subtensor" {
            return Err(OrderError::MetadataMismatch);
        }
        schema::require_path(view, root_type_id, &[b"pallet_limit_orders", b"VersionedOrder"])
            .map_err(OrderError::Schema)?;
        let decoded = decode::authorized(view, root_type_id, encoded)?;
        if decoded.fields.netuid == 0 {
            return Err(OrderError::RootNetUidNotAllowed);
        }
        if decoded.fields.signer != expected_signer {
            return Err(OrderError::SignerMismatch);
        }
        let terms_start = u32::try_from(decoded.terms_start).ok().ok_or(OrderError::Malformed)?;
        if terms_start != AUTHORIZED_TERMS_OFFSET {
            return Err(OrderError::MetadataMismatch);
        }
        let terms_len = encoded
            .len()
            .checked_sub(decoded.terms_start)
            .and_then(|len| u32::try_from(len).ok())
            .ok_or(OrderError::Malformed)?;
        let signer = offset_in(encoded, decoded.fields.signer).ok_or(OrderError::Malformed)?;
        if signer != AUTHORIZED_SIGNER_OFFSET {
            return Err(OrderError::MetadataMismatch);
        }
        let terms_version = if decoded.fields.has_linked_order.is_some() { 2 } else { 1 };
        Ok(Self {
            nonce: decoded.nonce,
            signer,
            terms_start,
            terms_len,
            netuid: decoded.fields.netuid,
            terms_version,
            reserved: 0,
        })
    }

    /// Returns the authorization nonce recorded by this order.
    #[must_use]
    pub const fn nonce(&self) -> u64 {
        self.nonce
    }

    /// Returns the subnet recorded by this order.
    #[must_use]
    pub const fn netuid(&self) -> u16 {
        self.netuid
    }

    /// Returns the inner `OrderTerms` version (`1` or `2`).
    #[must_use]
    pub const fn terms_version(&self) -> u8 {
        self.terms_version
    }

    // laws: unverified -- slices inner order terms via core::slice::get range
    /// Returns the SCALE-encoded inner `OrderTerms` slice from `encoded`, whose bytes match
    /// `VersionedOrder::V1` or `VersionedOrder::V2`.
    pub fn inner_terms<'bytes>(&self, encoded: &'bytes [u8]) -> Result<&'bytes [u8], PayloadError> {
        let (_, terms) = self.validated_parts(encoded)?;
        Ok(terms)
    }

    // laws: unverified -- hashes foreign ProofValueCursor authorized order via bittensor_crypto
    /// Computes the 32-byte BLAKE2b-256 authorized `order_id` for the order `value` holds under
    /// `genesis_hash`.
    pub fn order_id(
        &self,
        value: &ProofValueCursor<'_>,
        genesis_hash: &[u8; ORDER_ID_BYTES],
    ) -> Result<[u8; ORDER_ID_BYTES], PayloadError> {
        self.order_id_bytes(value.encoded(), genesis_hash)
    }

    // laws: unverified -- slices encoded order and hashes via foreign bittensor_crypto BLAKE2b
    /// Computes the 32-byte BLAKE2b-256 authorized `order_id` for `encoded` under `genesis_hash`.
    pub fn order_id_bytes(
        &self,
        encoded: &[u8],
        genesis_hash: &[u8; ORDER_ID_BYTES],
    ) -> Result<[u8; ORDER_ID_BYTES], PayloadError> {
        let (signer, terms) = self.validated_parts(encoded)?;
        let mut state = Blake2b::<ORDER_ID_BYTES>::EMPTY;
        state.update_public(ORDER_ID_DOMAIN);
        state.update_public(genesis_hash);
        state.update_public(signer);
        state.update_public(&self.nonce.to_le_bytes());
        state.update_public(terms);
        let mut digest = [0_u8; ORDER_ID_BYTES];
        state.finalize_public(&mut digest);
        Ok(digest)
    }

    // laws: unverified -- hashes foreign ProofValueCursor authorized order via SHAKE256
    /// Computes the 64-byte SHAKE256 `approval_commitment` for the order `value` holds under
    /// `genesis_hash`.
    pub fn approval_commitment(
        &self,
        value: &ProofValueCursor<'_>,
        genesis_hash: &[u8; ORDER_ID_BYTES],
    ) -> Result<[u8; APPROVAL_COMMITMENT_BYTES], PayloadError> {
        self.approval_commitment_bytes(value.encoded(), genesis_hash)
    }

    // laws: unverified -- slices encoded order and hashes via foreign bittensor_crypto SHAKE256
    /// Computes the 64-byte SHAKE256 `approval_commitment` for `encoded` under `genesis_hash`.
    pub fn approval_commitment_bytes(
        &self,
        encoded: &[u8],
        genesis_hash: &[u8; ORDER_ID_BYTES],
    ) -> Result<[u8; APPROVAL_COMMITMENT_BYTES], PayloadError> {
        let (signer, terms) = self.validated_parts(encoded)?;
        let mut xof = Shake256::EMPTY;
        xof.update(ORDER_APPROVAL_DOMAIN);
        xof.update(genesis_hash);
        xof.update(signer);
        xof.update(&self.nonce.to_le_bytes());
        xof.update(terms);
        let mut commitment = [0_u8; APPROVAL_COMMITMENT_BYTES];
        let mut reader = xof.reader();
        reader.squeeze(&mut commitment);
        Ok(commitment)
    }

    /// Validates that this record matches `encoded` and returns the signer and inner `OrderTerms`
    /// slice.
    fn validated_parts<'bytes>(
        &self,
        encoded: &'bytes [u8],
    ) -> Result<(&'bytes [u8; ACCOUNT_BYTES], &'bytes [u8]), PayloadError> {
        let invalid_offsets =
            self.terms_start != AUTHORIZED_TERMS_OFFSET || self.signer != AUTHORIZED_SIGNER_OFFSET;
        if self.reserved != 0 || self.netuid == 0 || invalid_offsets {
            return Err(PayloadError::InvalidOrder);
        }
        let expected_inner_tag = match self.terms_version {
            1 => 0_u8,
            2 => 1_u8,
            _ => return Err(PayloadError::InvalidOrder),
        };
        let terms_start = u32_to_usize(self.terms_start);
        let terms_end = terms_start
            .checked_add(u32_to_usize(self.terms_len))
            .ok_or(PayloadError::InvalidOrder)?;
        if terms_end != encoded.len() {
            return Err(PayloadError::InvalidOrder);
        }
        if encoded.first() != Some(&AUTHORIZED_VARIANT_INDEX)
            || encoded.get(1..terms_start) != Some(self.nonce.to_le_bytes().as_slice())
        {
            return Err(PayloadError::InvalidOrder);
        }
        let terms = encoded.get(terms_start..terms_end).ok_or(PayloadError::InvalidOrder)?;
        if terms.first() != Some(&expected_inner_tag) {
            return Err(PayloadError::InvalidOrder);
        }
        let signer = account_at(encoded, self.signer)?;
        Ok((signer, terms))
    }
}

/// Returns the offset of `part`, a part of `encoded`, as a `u32`.
fn offset_in(encoded: &[u8], part: &[u8]) -> Option<u32> {
    u32::try_from(part.as_ptr().addr().wrapping_sub(encoded.as_ptr().addr())).ok()
}

/// The record of `fields`, read from `encoded`, signed in `form` with a payload of
/// `payload_len` bytes; `None` when an offset or the length exceeds a `u32`.
fn record(
    encoded: &[u8],
    fields: &Fields<'_>,
    form: SigningForm,
    payload_len: usize,
) -> Option<Order> {
    let mut order = Order {
        amount: 0,
        limit_price: fields.limit_price,
        expiry: fields.expiry,
        chain_id: fields.chain_id,
        payload_len: u32::try_from(payload_len).ok()?,
        fee_rate: fields.fee_rate,
        max_slippage: fields.max_slippage.unwrap_or(0),
        linked_share: 0,
        signer: offset_in(encoded, fields.signer)?,
        hotkey: offset_in(encoded, fields.hotkey)?,
        fee_recipient: offset_in(encoded, fields.fee_recipient)?,
        provider: 0,
        relayers: 0,
        netuid: fields.netuid,
        relayer_count: 0,
        form: form.byte(),
        order_type: fields.order_type.byte(),
        linked: 0,
        has_relayers: 0,
        has_max_slippage: u8::from(fields.max_slippage.is_some()),
        partial_fills: u8::from(fields.partial_fills),
        version: 1,
        has_linked_order: 0,
    };
    match fields.amount {
        Amount::Fixed(amount) => order.amount = amount,
        Amount::Linked { provider, share } => {
            order.linked = 1;
            order.provider = offset_in(encoded, provider)?;
            order.linked_share = share;
        }
    }
    if let Some(accounts) = fields.relayers {
        order.has_relayers = 1;
        order.relayers = offset_in(encoded, accounts)?;
        order.relayer_count = u16::try_from(accounts.len() / ACCOUNT_BYTES).ok()?;
    }
    if let Some(linked_order) = fields.has_linked_order {
        order.version = 2;
        order.has_linked_order = u8::from(linked_order);
    }
    Some(order)
}

/// Returns the account at `offset` in `encoded`.
fn account_at(encoded: &[u8], offset: u32) -> Result<&[u8; ACCOUNT_BYTES], PayloadError> {
    let start = u32_to_usize(offset);
    let end = start.checked_add(ACCOUNT_BYTES).ok_or(PayloadError::InvalidOrder)?;
    encoded.get(start..end).and_then(<[u8]>::as_array).ok_or(PayloadError::InvalidOrder)
}

/// Returns `value` when `present` is one, `None` when zero.
const fn optional(present: u8, value: u32) -> Result<Option<u32>, PayloadError> {
    match present {
        0 => Ok(None),
        1 => Ok(Some(value)),
        _ => Err(PayloadError::InvalidOrder),
    }
}

/// Returns the flag a byte holds.
const fn flag(byte: u8) -> Result<bool, PayloadError> {
    match byte {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(PayloadError::InvalidOrder),
    }
}

/// Writes the wrapped payload of `raw` to `output`, which holds exactly its bytes.
fn wrap(raw: &[u8], output: &mut [u8]) -> Result<(), PayloadError> {
    if output.len() != WRAPPED_PAYLOAD_BYTES {
        return Err(PayloadError::InvalidOrder);
    }
    let Some((open, rest)) = output.split_first_chunk_mut::<{ BYTES_OPEN.len() }>() else {
        return Err(PayloadError::InvalidOrder);
    };
    let Some((digest, close)) = rest.split_first_chunk_mut::<{ hash::BLAKE2_256_BYTES }>() else {
        return Err(PayloadError::InvalidOrder);
    };
    copy(BYTES_OPEN, open)?;
    hash::blake2_256_public(raw, digest);
    copy(BYTES_CLOSE, close)
}

/// Copies `source` to the start of `output`, which is as long.
fn copy(source: &[u8], output: &mut [u8]) -> Result<(), PayloadError> {
    if source.len() != output.len() {
        return Err(PayloadError::InvalidOrder);
    }
    // reason: both slices have the same length, checked above.
    for (slot, &byte) in output.iter_mut().zip(source) {
        *slot = byte;
    }
    Ok(())
}

/// The `MultiSignature` of `signature` under the scheme `variant`.
fn multi_signature(
    variant: u8,
    signature: &[u8; ed25519::SIGNATURE_BYTES],
) -> [u8; MULTISIGNATURE_BYTES] {
    let mut encoded = [variant; MULTISIGNATURE_BYTES];
    // reason: the encoding holds the variant and then exactly the 64 signature bytes.
    for (slot, &byte) in encoded.iter_mut().skip(1).zip(signature) {
        *slot = byte;
    }
    encoded
}

/// Maps a readable payload that cannot be measured to a mismatch of the order's type.
const fn unmeasured(_: PayloadError) -> OrderError {
    OrderError::MetadataMismatch
}

/// Widens a `u32` to a `usize`; a target whose `usize` is narrower saturates.
pub(crate) fn u32_to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;

    /// Golden `inner_order_scale` from `evidence/m4/vectors.json` (`limit_orders_authorized`).
    const GOLDEN_INNER_ORDER_HEX: &str = "00111111111111111111111111111111111111111111111111111111111111111122222222222222222222222222222222222222222222222222222222222222222a0000d202964900000000009435770000000000204aa9d101000040420f0033333333333333333333333333333333333333333333333333333333333333330108555555555555555555555555555555555555555555555555555555555555555566666666666666666666666666666666666666666666666666666666666666660180de80022a0000000000000001";

    /// Golden 32-byte `authorized_order_id` from `evidence/m4/vectors.json`.
    const GOLDEN_ORDER_ID_HEX: &str =
        "6f56ca643c1f0394e9fcdf455e35a26ea6c5a98fc55099bf2fafbba3a2b728cf";

    /// Golden 64-byte `approval_commitment` from `evidence/m4/vectors.json`.
    const GOLDEN_APPROVAL_COMMITMENT_HEX: &str = "9396264c9fb37a318f5f7b1be8c3f6927d1df239f4ed5e4717c70ed45502ff4658dfe71000cce5a13566d192bea9b8f577929c948694850dbd9f1a9d346ef73e";

    /// Decodes a lowercase hex string into bytes.
    fn decode_hex(hex: &str) -> Vec<u8> {
        let bytes = hex.as_bytes();
        let mut output = Vec::with_capacity(bytes.len() / 2);
        for pair in bytes.as_chunks::<2>().0 {
            let high = hex_nibble(pair[0]);
            let low = hex_nibble(pair[1]);
            output.push((high << 4_u32) | low);
        }
        output
    }

    /// Decodes one ASCII hex digit.
    fn hex_nibble(byte: u8) -> u8 {
        match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            _ => panic!("invalid hex digit"),
        }
    }

    /// Appends the SCALE compact encoding of `value` to `output`.
    fn push_compact(value: usize, output: &mut Vec<u8>) {
        let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let len = compact::encode_into(u128::try_from(value).unwrap(), &mut buffer).unwrap();
        output.extend_from_slice(&buffer[..len]);
    }

    /// Appends a SCALE-encoded byte slice to `output`.
    fn push_text(text: &[u8], output: &mut Vec<u8>) {
        push_compact(text.len(), output);
        output.extend_from_slice(text);
    }

    /// Appends a scale-info type path to `output`.
    fn push_path(path: &[&[u8]], output: &mut Vec<u8>) {
        push_compact(path.len(), output);
        for segment in path {
            push_text(segment, output);
        }
    }

    /// Appends a field descriptor to `output`.
    fn push_field(name: Option<&[u8]>, type_ref: &[u8], output: &mut Vec<u8>) {
        match name {
            Some(label) => {
                output.push(1);
                push_text(label, output);
            }
            None => output.push(0),
        }
        output.extend_from_slice(type_ref);
        output.push(0);
    }

    /// Appends a composite leaf to `output`.
    fn push_composite_leaf(
        path: &[&[u8]],
        fields: &[(Option<&[u8]>, &[u8])],
        type_id: usize,
        output: &mut Vec<u8>,
    ) {
        push_path(path, output);
        output.push(0);
        push_compact(fields.len(), output);
        for &(name, type_ref) in fields {
            push_field(name, type_ref, output);
        }
        push_compact(type_id, output);
    }

    /// Appends an enum variant leaf to `output`.
    fn push_variant_leaf(
        path: &[&[u8]],
        name: &[u8],
        fields: &[(Option<&[u8]>, &[u8])],
        index: usize,
        type_id: usize,
        output: &mut Vec<u8>,
    ) {
        push_path(path, output);
        output.push(1);
        push_text(name, output);
        push_compact(fields.len(), output);
        for &(field_name, type_ref) in fields {
            push_field(field_name, type_ref, output);
        }
        push_compact(index, output);
        push_compact(type_id, output);
    }

    /// Encodes a `TypeRef::PerId(id)` byte vector.
    fn per_id(id: usize) -> Vec<u8> {
        let mut bytes = alloc::vec![22_u8];
        push_compact(id, &mut bytes);
        bytes
    }

    /// Leaf count of the synthetic `VersionedOrder` proof tree.
    const ORDER_PROOF_LEAVES: usize = 32;

    /// RFC-0078 `TypeRef` encoding for primitive `bool`.
    const BOOL_REF: &[u8] = &[0];

    /// RFC-0078 `TypeRef` encoding for primitive `u16`.
    const U16_REF: &[u8] = &[4];

    /// RFC-0078 `TypeRef` encoding for primitive `u32`.
    const U32_REF: &[u8] = &[5];

    /// RFC-0078 `TypeRef` encoding for primitive `u64`.
    const U64_REF: &[u8] = &[6];

    /// Builds a complete 32-leaf RFC-0078 value envelope covering `VersionedOrder::{V1, V2,
    /// Authorized}` and `OrderTerms::{V1, V2}` for `node-subtensor`.
    fn build_versioned_order_envelope() -> Vec<u8> {
        build_versioned_order_envelope_with_v1_price_ref(U64_REF)
    }

    /// Builds the 32-leaf synthetic `VersionedOrder` envelope with a configurable V1
    /// `amount`/`limit_price` `TypeRef`.
    #[expect(
        clippy::too_many_lines,
        reason = "test helper builds one 32-leaf synthetic proof tree"
    )]
    fn build_versioned_order_envelope_with_v1_price_ref(v1_price_ref: &[u8]) -> Vec<u8> {
        let r0 = per_id(0);
        let r_acct = per_id(1);
        let r_h256 = per_id(2);
        let r_netuid = per_id(3);
        let r_perbill = per_id(4);
        let r_order_type = per_id(5);
        let r_seq_acct = per_id(6);
        let r_bounded = per_id(7);
        let r_opt_relayer = per_id(8);
        let r_opt_perbill = per_id(9);
        let r_order_amount = per_id(10);
        let r_order_v1 = per_id(11);
        let r_order_v2 = per_id(12);
        let r_order_terms = per_id(13);

        let mut proof = Vec::new();
        push_compact(ORDER_PROOF_LEAVES, &mut proof);

        // Leaf 0: [u8; 32]
        proof.extend_from_slice(&[0, 3]);
        proof.extend_from_slice(&32_u32.to_le_bytes());
        proof.push(3);
        push_compact(0, &mut proof);

        // Leaf 1: AccountId32
        push_composite_leaf(
            &[b"sp_core", b"crypto", b"AccountId32"],
            &[(None, &r0)],
            1,
            &mut proof,
        );

        // Leaf 2: H256
        push_composite_leaf(&[b"primitive_types", b"H256"], &[(None, &r0)], 2, &mut proof);

        // Leaf 3: NetUid
        push_composite_leaf(
            &[b"subtensor_runtime_common", b"NetUid"],
            &[(None, U16_REF)],
            3,
            &mut proof,
        );

        // Leaf 4: Perbill
        push_composite_leaf(
            &[b"sp_arithmetic", b"per_things", b"Perbill"],
            &[(None, U32_REF)],
            4,
            &mut proof,
        );

        // Leaves 5..=7: OrderType
        let ot_path: &[&[u8]] = &[b"pallet_limit_orders", b"OrderType"];
        push_variant_leaf(ot_path, b"LimitBuy", &[], 0, 5, &mut proof);
        push_variant_leaf(ot_path, b"TakeProfit", &[], 1, 5, &mut proof);
        push_variant_leaf(ot_path, b"StopLoss", &[], 2, 5, &mut proof);

        // Leaf 8: Sequence<AccountId32>
        proof.extend_from_slice(&[0, 2]);
        proof.extend_from_slice(&r_acct);
        push_compact(6, &mut proof);

        // Leaf 9: BoundedVec<AccountId32>
        push_composite_leaf(
            &[b"bounded_collections", b"bounded_vec", b"BoundedVec"],
            &[(None, &r_seq_acct)],
            7,
            &mut proof,
        );

        // Leaves 10..=11: Option<BoundedVec<AccountId32>>
        push_variant_leaf(&[], b"None", &[], 0, 8, &mut proof);
        push_variant_leaf(&[], b"Some", &[(None, &r_bounded)], 1, 8, &mut proof);

        // Leaves 12..=13: Option<Perbill>
        push_variant_leaf(&[], b"None", &[], 0, 9, &mut proof);
        push_variant_leaf(&[], b"Some", &[(None, &r_perbill)], 1, 9, &mut proof);

        // Leaves 14..=15: OrderAmount
        let oa_path: &[&[u8]] = &[b"pallet_limit_orders", b"v2", b"OrderAmount"];
        push_variant_leaf(oa_path, b"Fixed", &[(None, U64_REF)], 0, 10, &mut proof);
        push_variant_leaf(
            oa_path,
            b"LinkedPercentage",
            &[(Some(b"provider"), &r_h256), (Some(b"pct"), &r_perbill)],
            1,
            10,
            &mut proof,
        );

        // Leaf 16: Order (V1)
        push_composite_leaf(
            &[b"pallet_limit_orders", b"Order"],
            &[
                (Some(b"signer"), &r_acct),
                (Some(b"hotkey"), &r_acct),
                (Some(b"netuid"), &r_netuid),
                (Some(b"order_type"), &r_order_type),
                (Some(b"amount"), v1_price_ref),
                (Some(b"limit_price"), v1_price_ref),
                (Some(b"expiry"), U64_REF),
                (Some(b"fee_rate"), &r_perbill),
                (Some(b"fee_recipient"), &r_acct),
                (Some(b"relayer"), &r_opt_relayer),
                (Some(b"max_slippage"), &r_opt_perbill),
                (Some(b"chain_id"), U64_REF),
                (Some(b"partial_fills_enabled"), BOOL_REF),
            ],
            11,
            &mut proof,
        );

        // Leaf 17: OrderV2
        push_composite_leaf(
            &[b"pallet_limit_orders", b"v2", b"OrderV2"],
            &[
                (Some(b"signer"), &r_acct),
                (Some(b"hotkey"), &r_acct),
                (Some(b"netuid"), &r_netuid),
                (Some(b"order_type"), &r_order_type),
                (Some(b"amount"), &r_order_amount),
                (Some(b"limit_price"), U64_REF),
                (Some(b"expiry"), U64_REF),
                (Some(b"fee_rate"), &r_perbill),
                (Some(b"fee_recipient"), &r_acct),
                (Some(b"relayer"), &r_opt_relayer),
                (Some(b"max_slippage"), &r_opt_perbill),
                (Some(b"chain_id"), U64_REF),
                (Some(b"partial_fills_enabled"), BOOL_REF),
                (Some(b"has_linked_order"), BOOL_REF),
            ],
            12,
            &mut proof,
        );

        // Leaves 18..=19: OrderTerms
        let terms_path: &[&[u8]] = &[b"pallet_limit_orders", b"OrderTerms"];
        push_variant_leaf(terms_path, b"V1", &[(None, &r_order_v1)], 0, 13, &mut proof);
        push_variant_leaf(terms_path, b"V2", &[(None, &r_order_v2)], 1, 13, &mut proof);

        // Leaves 20..=22: VersionedOrder
        let vo_path: &[&[u8]] = &[b"pallet_limit_orders", b"VersionedOrder"];
        push_variant_leaf(vo_path, b"V1", &[(None, &r_order_v1)], 0, 14, &mut proof);
        push_variant_leaf(vo_path, b"V2", &[(None, &r_order_v2)], 1, 14, &mut proof);
        push_variant_leaf(
            vo_path,
            b"Authorized",
            &[(Some(b"nonce"), U64_REF), (Some(b"terms"), &r_order_terms)],
            2,
            14,
            &mut proof,
        );

        // Leaves 23..=31: 9 empty padding composites (type_id 15..=23)
        for id in 15..24 {
            proof.extend_from_slice(&[0, 0, 0]);
            push_compact(id, &mut proof);
        }

        // Leaf tree indexes: 31..63
        push_compact(ORDER_PROOF_LEAVES, &mut proof);
        for index in (ORDER_PROOF_LEAVES - 1)..(2 * ORDER_PROOF_LEAVES - 1) {
            proof.extend_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
        }
        // 0 sibling hashes.
        proof.push(0);
        // ExtrinsicMetadata: version 4, address/call/signature = u8, 0 extensions.
        proof.extend_from_slice(&[4, 3, 3, 3, 0]);
        // DigestFields: spec_version 499, spec_name "node-subtensor", ss58 42, decimals 9, "TAO".
        proof.extend_from_slice(&499_u32.to_le_bytes());
        push_text(b"node-subtensor", &mut proof);
        proof.extend_from_slice(&42_u16.to_le_bytes());
        proof.push(9);
        push_text(b"TAO", &mut proof);

        // Value envelope: version 1, TypeRef::PerId(14), proof.
        let mut envelope = alloc::vec![1_u8];
        envelope.extend_from_slice(&per_id(14));
        envelope.extend_from_slice(&proof);
        envelope
    }

    fn sample_order(form: SigningForm, encoded: &[u8]) -> Order {
        let fields = Fields {
            signer: encoded[0..32].as_array().unwrap(),
            hotkey: encoded[32..64].as_array().unwrap(),
            netuid: 1,
            order_type: OrderType::LimitBuy,
            amount: Amount::Fixed(100),
            limit_price: 200,
            expiry: 300,
            fee_rate: 1_000,
            fee_recipient: encoded[64..96].as_array().unwrap(),
            relayers: None,
            max_slippage: None,
            chain_id: 42,
            partial_fills: false,
            has_linked_order: None,
        };
        let payload_len = match form {
            SigningForm::Raw => encoded.len(),
            SigningForm::Wrapped => WRAPPED_PAYLOAD_BYTES,
            SigningForm::Readable => readable::byte_len(&fields, 42).unwrap(),
        };
        record(encoded, &fields, form, payload_len).unwrap()
    }

    #[test]
    fn wrap_failure_leaves_output_untouched() {
        let raw = [0x11_u8; 16];
        let mut short = [0xA5_u8; WRAPPED_PAYLOAD_BYTES - 1];
        assert_eq!(wrap(&raw, &mut short), Err(PayloadError::InvalidOrder));
        assert_eq!(short, [0xA5_u8; WRAPPED_PAYLOAD_BYTES - 1]);

        let mut long = [0xA5_u8; WRAPPED_PAYLOAD_BYTES + 1];
        assert_eq!(wrap(&raw, &mut long), Err(PayloadError::InvalidOrder));
        assert_eq!(long, [0xA5_u8; WRAPPED_PAYLOAD_BYTES + 1]);
    }

    #[test]
    fn readable_payload_and_message_failures_leave_output_untouched() {
        let encoded = [0x22_u8; 96];
        let mut order = sample_order(SigningForm::Readable, &encoded);
        let original_len = order.payload_len;

        // Invalid base58 prefix fails before writing any bytes to output.
        let mut output = [0x5A_u8; 512];
        assert_eq!(
            order.signing_payload_bytes(&encoded, 46, &mut output),
            Err(PayloadError::MetadataMismatch)
        );
        assert!(output.iter().all(|&byte| byte == 0x5A));

        // Tampered payload_len (too short and too long) fails without mutating output.
        order.payload_len = original_len - 1;
        assert_eq!(
            order.signing_payload_bytes(&encoded, 42, &mut output),
            Err(PayloadError::InvalidOrder)
        );
        assert!(output.iter().all(|&byte| byte == 0x5A));

        order.payload_len = original_len + 1;
        assert_eq!(
            order.signing_payload_bytes(&encoded, 42, &mut output),
            Err(PayloadError::InvalidOrder)
        );
        assert!(output.iter().all(|&byte| byte == 0x5A));

        // Hashed readable message rejects tampered payload_len without mutating output.
        order.payload_len = u32::try_from(MAX_LEDGER_SIGN_BYTES + 10).unwrap();
        let mut digest_out = [0x5A_u8; hash::BLAKE2_256_BYTES];
        assert_eq!(
            order.signing_message_bytes(&encoded, 42, &mut digest_out),
            Err(PayloadError::InvalidOrder)
        );
        assert_eq!(digest_out, [0x5A_u8; hash::BLAKE2_256_BYTES]);
    }

    #[test]
    fn verification_message_checks_raw_payload_length() {
        let encoded = [0x33_u8; 96];
        let mut order = sample_order(SigningForm::Raw, &encoded);
        let mut storage = [0x7E_u8; MAX_LEDGER_SIGN_BYTES];
        assert_eq!(order.verification_message(&encoded, 42, &mut storage), Ok(&encoded[..]));
        order.payload_len = 95;
        assert_eq!(
            order.verification_message(&encoded, 42, &mut storage),
            Err(PayloadError::InvalidOrder)
        );
        assert_eq!(storage, [0x7E_u8; MAX_LEDGER_SIGN_BYTES]);
    }

    #[test]
    fn authorized_order_matches_upstream_golden_order_id_and_approval_commitment() {
        let envelope = build_versioned_order_envelope();
        let inner = decode_hex(GOLDEN_INNER_ORDER_HEX);
        let expected_id = decode_hex(GOLDEN_ORDER_ID_HEX);
        let expected_commitment = decode_hex(GOLDEN_APPROVAL_COMMITMENT_HEX);
        let signer = [0x11_u8; ACCOUNT_BYTES];
        let genesis_hash = [0x44_u8; ORDER_ID_BYTES];
        let nonce = 42_u64;

        let mut authorized_encoded = Vec::with_capacity(9 + inner.len());
        authorized_encoded.push(AUTHORIZED_VARIANT_INDEX);
        authorized_encoded.extend_from_slice(&nonce.to_le_bytes());
        authorized_encoded.extend_from_slice(&inner);

        let mut scratch = alloc::vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let cursor = ProofValueCursor::open(&envelope, &authorized_encoded, &mut scratch).unwrap();

        // Detached signing of VersionedOrder::Authorized MUST be rejected for every form.
        for form in [SigningForm::Raw, SigningForm::Wrapped, SigningForm::Readable] {
            assert_eq!(Order::try_new(&cursor, &signer, form), Err(OrderError::UnsupportedVariant));
        }

        // AuthorizedOrder validates and computes exact order_id & 64-byte approval_commitment.
        let authorized = AuthorizedOrder::try_new(&cursor, &signer).unwrap();
        assert_eq!(authorized.nonce(), nonce);
        assert_eq!(authorized.netuid(), 42);
        assert_eq!(authorized.terms_version(), 1);
        assert_eq!(authorized.inner_terms(&authorized_encoded), Ok(inner.as_slice()));

        let order_id = authorized.order_id(&cursor, &genesis_hash).unwrap();
        assert_eq!(order_id.as_slice(), expected_id.as_slice());

        let commitment = authorized.approval_commitment(&cursor, &genesis_hash).unwrap();
        assert_eq!(commitment.as_slice(), expected_commitment.as_slice());

        // Signer mismatch and root netuid are rejected.
        let wrong_signer = [0x99_u8; ACCOUNT_BYTES];
        assert_eq!(
            AuthorizedOrder::try_new(&cursor, &wrong_signer),
            Err(OrderError::SignerMismatch)
        );

        // Passing a V1 order to AuthorizedOrder is rejected.
        let mut v1_scratch = alloc::vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let v1_cursor = ProofValueCursor::open(&envelope, &inner, &mut v1_scratch).unwrap();
        assert_eq!(
            AuthorizedOrder::try_new(&v1_cursor, &signer),
            Err(OrderError::UnsupportedVariant)
        );
        // Existing V1 detached signing continues to work unchanged.
        let _: Order = Order::try_new(&v1_cursor, &signer, SigningForm::Raw).unwrap();

        // Tampered encoded bytes or tampered record fail cleanly.
        let mut wrong_nonce = authorized_encoded.clone();
        wrong_nonce[1] ^= 1;
        assert_eq!(
            authorized.order_id_bytes(&wrong_nonce, &genesis_hash),
            Err(PayloadError::InvalidOrder)
        );
        assert_eq!(
            authorized.approval_commitment_bytes(&wrong_nonce, &genesis_hash),
            Err(PayloadError::InvalidOrder)
        );

        // Corrupted record fields (`signer != 10` or `netuid == 0`) are rejected before hashing.
        for tampered in [
            AuthorizedOrder { signer: AUTHORIZED_TERMS_OFFSET, ..authorized },
            AuthorizedOrder { signer: AUTHORIZED_SIGNER_OFFSET + 1, ..authorized },
            AuthorizedOrder { netuid: 0, ..authorized },
        ] {
            assert_eq!(tampered.inner_terms(&authorized_encoded), Err(PayloadError::InvalidOrder));
            assert_eq!(
                tampered.order_id_bytes(&authorized_encoded, &genesis_hash),
                Err(PayloadError::InvalidOrder)
            );
            assert_eq!(
                tampered.approval_commitment_bytes(&authorized_encoded, &genesis_hash),
                Err(PayloadError::InvalidOrder)
            );
        }
    }

    #[test]
    fn authorized_order_supports_v2_terms_and_rejects_root_netuid() {
        let envelope = build_versioned_order_envelope();
        let signer = [0x11_u8; ACCOUNT_BYTES];
        let hotkey = [0x22_u8; ACCOUNT_BYTES];
        let fee_recipient = [0x33_u8; ACCOUNT_BYTES];
        let provider = [0x77_u8; ORDER_ID_BYTES];
        let genesis_hash = [0x44_u8; ORDER_ID_BYTES];
        let nonce = 7_u64;

        let build_v2 = |netuid: u16| -> Vec<u8> {
            let mut inner = Vec::new();
            inner.push(1); // OrderTerms::V2
            inner.extend_from_slice(&signer);
            inner.extend_from_slice(&hotkey);
            inner.extend_from_slice(&netuid.to_le_bytes());
            inner.push(2); // StopLoss
            inner.push(1); // OrderAmount::LinkedPercentage
            inner.extend_from_slice(&provider);
            inner.extend_from_slice(&500_000_000_u32.to_le_bytes());
            inner.extend_from_slice(&2_000_000_000_u64.to_le_bytes()); // limit_price
            inner.extend_from_slice(&3_000_000_000_u64.to_le_bytes()); // expiry
            inner.extend_from_slice(&1_000_000_u32.to_le_bytes()); // fee_rate
            inner.extend_from_slice(&fee_recipient);
            inner.push(0); // relayer = None
            inner.push(0); // max_slippage = None
            inner.extend_from_slice(&945_u64.to_le_bytes()); // chain_id
            inner.push(0); // partial_fills_enabled = false
            inner.push(1); // has_linked_order = true
            let mut full = Vec::with_capacity(9 + inner.len());
            full.push(AUTHORIZED_VARIANT_INDEX);
            full.extend_from_slice(&nonce.to_le_bytes());
            full.extend_from_slice(&inner);
            full
        };

        // Valid V2 authorized order on subnet 5.
        let v2_encoded = build_v2(5);
        let mut scratch = alloc::vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let cursor = ProofValueCursor::open(&envelope, &v2_encoded, &mut scratch).unwrap();
        let authorized = AuthorizedOrder::try_new(&cursor, &signer).unwrap();
        assert_eq!(authorized.nonce(), nonce);
        assert_eq!(authorized.netuid(), 5);
        assert_eq!(authorized.terms_version(), 2);

        let mut expected_id_state = Blake2b::<ORDER_ID_BYTES>::EMPTY;
        expected_id_state.update_public(ORDER_ID_DOMAIN);
        expected_id_state.update_public(&genesis_hash);
        expected_id_state.update_public(&signer);
        expected_id_state.update_public(&nonce.to_le_bytes());
        expected_id_state.update_public(&v2_encoded[9..]);
        let mut expected_id = [0_u8; ORDER_ID_BYTES];
        expected_id_state.finalize_public(&mut expected_id);
        assert_eq!(authorized.order_id(&cursor, &genesis_hash), Ok(expected_id));

        let mut expected_xof = Shake256::EMPTY;
        expected_xof.update(ORDER_APPROVAL_DOMAIN);
        expected_xof.update(&genesis_hash);
        expected_xof.update(&signer);
        expected_xof.update(&nonce.to_le_bytes());
        expected_xof.update(&v2_encoded[9..]);
        let mut expected_commitment = [0_u8; APPROVAL_COMMITMENT_BYTES];
        expected_xof.reader().squeeze(&mut expected_commitment);
        assert_eq!(authorized.approval_commitment(&cursor, &genesis_hash), Ok(expected_commitment));

        // Root subnet (netuid == 0) is rejected.
        let root_encoded = build_v2(0);
        let mut root_scratch = alloc::vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let root_cursor =
            ProofValueCursor::open(&envelope, &root_encoded, &mut root_scratch).unwrap();
        assert_eq!(
            AuthorizedOrder::try_new(&root_cursor, &signer),
            Err(OrderError::RootNetUidNotAllowed)
        );
    }

    #[test]
    fn v1_shared_non_u64_amount_and_limit_price_reports_schema_error() {
        let envelope = build_versioned_order_envelope_with_v1_price_ref(U32_REF);
        let signer = [0x11_u8; ACCOUNT_BYTES];
        let mut encoded = Vec::new();
        encoded.push(0); // VersionedOrder::V1
        encoded.extend_from_slice(&signer);
        encoded.extend_from_slice(&[0x22_u8; ACCOUNT_BYTES]); // hotkey
        encoded.extend_from_slice(&1_u16.to_le_bytes()); // netuid
        encoded.push(0); // LimitBuy
        encoded.extend_from_slice(&100_u32.to_le_bytes()); // amount (u32, 4 bytes)
        encoded.extend_from_slice(&200_u32.to_le_bytes()); // limit_price (u32, 4 bytes)
        encoded.extend_from_slice(&300_u64.to_le_bytes()); // expiry
        encoded.extend_from_slice(&1_000_u32.to_le_bytes()); // fee_rate
        encoded.extend_from_slice(&[0x33_u8; ACCOUNT_BYTES]); // fee_recipient
        encoded.push(0); // relayer = None
        encoded.push(0); // max_slippage = None
        encoded.extend_from_slice(&42_u64.to_le_bytes()); // chain_id
        encoded.push(0); // partial_fills_enabled

        let mut scratch = alloc::vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let cursor = ProofValueCursor::open(&envelope, &encoded, &mut scratch).unwrap();
        assert_eq!(
            Order::try_new(&cursor, &signer, SigningForm::Raw),
            Err(OrderError::Schema(SchemaError::MetadataMismatch))
        );
    }
}
