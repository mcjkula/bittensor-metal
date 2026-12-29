//! The btauth/1 exports: signing payloads, HTTP headers, `BTHMSG01` envelopes, header decoding,
//! and request verification for `sr25519`, `ed25519`, `hashed`, and `hashed-ed25519`.

use core::ptr::NonNull;

use bittensor_rpc::btauth::{
    self, DecodeError, DecodedHeaders, EncodeError, EnvelopeError, HashedEnvelopeInput, Headers,
    Payload, ReceiverPolicy, Signature, SignatureScheme, SignedHeaders, VerifyError, VerifyRequest,
};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::range::{Extent, Separated};
use crate::slice::{self, MutSlice, Scratch, Slice};
use crate::status::Status;
use crate::subtensor::authorization::{HashedCommitment, HashedMessageEnvelope};

/// `btauth/1` scheme tag for classical `ed25519`.
pub const BTAUTH_SCHEME_ED25519: u32 = 0;

/// `btauth/1` scheme tag for classical `sr25519`.
pub const BTAUTH_SCHEME_SR25519: u32 = 1;

/// `btauth/1` scheme tag for Hashed v1 `sr25519` (`"hashed"`).
pub const BTAUTH_SCHEME_HASHED_SR25519: u32 = 2;

/// `btauth/1` scheme tag for Hashed v1 `ed25519` (`"hashed-ed25519"`).
pub const BTAUTH_SCHEME_HASHED_ED25519: u32 = 3;

/// `btauth/1` receiver policy requiring `X-Bittensor-Receiver` to match `server_hotkey`.
pub const BTAUTH_RECEIVER_REQUIRED: u32 = 0;

/// `btauth/1` receiver policy accepting either an absent header or a match with `server_hotkey`.
pub const BTAUTH_RECEIVER_OPTIONAL: u32 = 1;

/// Inputs for building a 138-byte `BTHMSG01` envelope (`BtRpcBtauthHashedEnvelopeInput`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BtauthHashedEnvelopeInput {
    /// Finalized on-chain generation (`>= 1`).
    pub generation: u64,
    /// Initial 32-byte key commitment from the Hashed v1 descriptor.
    pub initial_commitment: HashedCommitment,
    /// Generation-0 32-byte public key.
    pub public_key: [u8; btauth::ACCOUNT_BYTES],
    /// 64-byte signature over the `bittensor/hashed/v1/message` payload.
    pub signature: [u8; btauth::SIGNATURE_BYTES],
    /// `BT_RPC_BTAUTH_SCHEME_HASHED_SR25519` (`2`) or `..._HASHED_ED25519` (`3`).
    pub scheme: u32,
}

/// Decoded fields of a `btauth/1` HTTP header block (`BtRpcBtauthDecodedHeaders`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BtauthDecodedHeaders {
    /// Nonce in nanoseconds.
    pub nonce_ns: u64,
    /// Borrowed `X-Bittensor-Hotkey` SS58 slice inside the caller's header buffer.
    pub sender: Slice,
    /// Borrowed `X-Bittensor-Receiver` SS58 slice when `has_receiver != 0`, else empty.
    pub receiver: Slice,
    /// Borrowed decoded signature bytes inside the caller's signature output buffer.
    pub signature: Slice,
    /// `BT_RPC_BTAUTH_SCHEME_*`.
    pub scheme: u32,
    /// `BT_BOOL_TRUE` (`1`) when `X-Bittensor-Receiver` was present, else `BT_BOOL_FALSE` (`0`).
    pub has_receiver: u8,
}

/// Trusted server-side inputs for verifying a `btauth/1` HTTP request (`BtRpcBtauthVerifyRequest`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BtauthVerifyRequest {
    /// HTTP method as received.
    pub method: Slice,
    /// Request target (`path` plus optional `?query`) as received.
    pub target: Slice,
    /// Raw HTTP request body bytes.
    pub body: Slice,
    /// Server SS58 hotkey bound by `receiver_policy`.
    pub server_hotkey: Slice,
    /// Caller-trusted `BT_RPC_BTAUTH_SCHEME_*`.
    pub expected_scheme: u32,
    /// `BT_RPC_BTAUTH_RECEIVER_REQUIRED` (`0`) or `..._OPTIONAL` (`1`).
    pub receiver_policy: u32,
}

/// Alignment of [`BtauthDecodedHeaders`].
const DECODED_HEADERS_ALIGN: usize =
    if align_of::<u64>() > align_of::<usize>() { align_of::<u64>() } else { align_of::<usize>() };

const _: () = assert!(
    size_of::<HashedMessageEnvelope>() == btauth::HASHED_SIGNATURE_BYTES
        && size_of::<BtauthHashedEnvelopeInput>()
            == (size_of::<u64>() + 32 + 32 + 64 + size_of::<u32>())
                .next_multiple_of(align_of::<u64>())
        && align_of::<BtauthHashedEnvelopeInput>() == align_of::<u64>()
        && size_of::<BtauthDecodedHeaders>()
            == (size_of::<u64>() + 3 * size_of::<Slice>() + size_of::<u32>() + 1)
                .next_multiple_of(DECODED_HEADERS_ALIGN)
        && align_of::<BtauthDecodedHeaders>() == DECODED_HEADERS_ALIGN
        && size_of::<BtauthVerifyRequest>() == 4 * size_of::<Slice>() + 2 * size_of::<u32>()
        && align_of::<BtauthVerifyRequest>() == align_of::<usize>(),
    "btauth/1 Release 499 carriers match C ABI layout",
);

/// The header's `BtRpcBtauthRequest`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BtauthRequest {
    /// The HTTP method.
    pub method: Slice,
    /// The request target.
    pub target: Slice,
    /// The request body.
    pub body: Slice,
    /// The nonce, in nanoseconds.
    pub nonce_ns: u64,
    /// The signer's SS58 address.
    pub sender: Slice,
    /// The receiver's SS58 address, when there is one.
    pub receiver: Option<NonNull<Slice>>,
}

/// Alignment of [`BtauthRequest`].
const BTAUTH_REQUEST_ALIGN: usize =
    if align_of::<u64>() > align_of::<usize>() { align_of::<u64>() } else { align_of::<usize>() };

/// Byte size of [`BtauthRequest`].
const BTAUTH_REQUEST_BYTES: usize =
    (4 * size_of::<Slice>() + size_of::<u64>() + size_of::<usize>())
        .next_multiple_of(BTAUTH_REQUEST_ALIGN);

const _: () = assert!(
    size_of::<BtauthRequest>() == BTAUTH_REQUEST_BYTES
        && align_of::<BtauthRequest>() == BTAUTH_REQUEST_ALIGN,
    "BtRpcBtauthRequest layout",
);

/// Writes the btauth/1 payload an ed25519 signer signs to the start of `out` and its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length.
///
/// # Safety
///
/// `request`, when not null and aligned, is readable along with its slices; `receiver`, when not
/// null, is a readable slice of readable memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_payload_ed25519_encode(
    request: Option<NonNull<BtauthRequest>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { payload(SignatureScheme::Ed25519, request, output, out_written) })
}

/// Writes the btauth/1 payload an sr25519 signer signs to the start of `out` and its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length.
///
/// # Safety
///
/// As [`bt_rpc_btauth_payload_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_payload_sr25519_encode(
    request: Option<NonNull<BtauthRequest>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { payload(SignatureScheme::Sr25519, request, output, out_written) })
}

/// Writes the btauth/1 headers of an ed25519 `signature` to the start of `out` and their length
/// to `out_written`; on a short `out` only `out_written` changes, to the length.
///
/// # Safety
///
/// `sender` describes readable caller memory; `receiver`, when not null, is a readable slice of
/// readable memory; `signature`, when not null, is valid for a read; `out` describes writable
/// caller memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_headers_ed25519_encode(
    nonce_ns: u64,
    sender: Slice,
    receiver: Option<NonNull<Slice>>,
    signature: Option<NonNull<Ed25519Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        headers(
            SignatureScheme::Ed25519,
            nonce_ns,
            sender,
            receiver,
            signature.map(NonNull::cast::<[u8; btauth::SIGNATURE_BYTES]>),
            output,
            output_written,
        )
    })
}

/// Writes the btauth/1 headers of an sr25519 `signature` to the start of `output` and their length
/// to `output_written`; on a short `output` only `output_written` changes, to the length.
///
/// # Safety
///
/// As [`bt_rpc_btauth_headers_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_headers_sr25519_encode(
    nonce_ns: u64,
    sender: Slice,
    receiver: Option<NonNull<Slice>>,
    signature: Option<NonNull<Sr25519Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        headers(
            SignatureScheme::Sr25519,
            nonce_ns,
            sender,
            receiver,
            signature.map(NonNull::cast::<[u8; btauth::SIGNATURE_BYTES]>),
            output,
            output_written,
        )
    })
}

/// Writes the btauth/1 payload for a Hashed v1 `sr25519` (`"hashed"`) signer to `output` and its
/// length to `output_written`; on a short `output`, only `output_written` changes.
///
/// # Safety
///
/// As [`bt_rpc_btauth_payload_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_payload_hashed_encode(
    request: Option<NonNull<BtauthRequest>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        payload(SignatureScheme::Hashed, request, output, output_written)
    })
}

/// Writes the btauth/1 payload for a Hashed v1 `ed25519` (`"hashed-ed25519"`) signer to `output`
/// and its length to `output_written`; on a short `output`, only `output_written` changes.
///
/// # Safety
///
/// As [`bt_rpc_btauth_payload_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_payload_hashed_ed25519_encode(
    request: Option<NonNull<BtauthRequest>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        payload(SignatureScheme::HashedEd25519, request, output, output_written)
    })
}

/// Writes the btauth/1 headers carrying a 138-byte `"hashed"` `BTHMSG01` `*envelope` to `output`
/// and their length to `output_written`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_headers_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_headers_hashed_encode(
    nonce_ns: u64,
    sender: Slice,
    receiver: Option<NonNull<Slice>>,
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        hashed_headers(
            SignatureScheme::Hashed,
            nonce_ns,
            sender,
            receiver,
            envelope,
            output,
            output_written,
        )
    })
}

/// Writes the btauth/1 headers carrying a 138-byte `"hashed-ed25519"` `BTHMSG01` `*envelope` to
/// `output` and their length to `output_written`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_headers_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_headers_hashed_ed25519_encode(
    nonce_ns: u64,
    sender: Slice,
    receiver: Option<NonNull<Slice>>,
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        hashed_headers(
            SignatureScheme::HashedEd25519,
            nonce_ns,
            sender,
            receiver,
            envelope,
            output,
            output_written,
        )
    })
}

/// Encodes a 138-byte `BTHMSG01` hashed v1 signature envelope into `output_envelope` and writes
/// the bound permanent 32-byte account identifier to `output_account_id`.
///
/// # Safety
///
/// `input` (aligned) is readable; `output_envelope` and `output_account_id` are writable and
/// separated from `input` and each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_hashed_envelope_encode(
    input: Option<NonNull<BtauthHashedEnvelopeInput>>,
    output_envelope: Option<NonNull<HashedMessageEnvelope>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        hashed_envelope_encode(input, output_envelope, output_account_id)
    })
}

/// Decodes a `btauth/1` HTTP header block into `output_headers`, writing decoded signature bytes
/// (`64` for classical, `138` for hashed) into `signature_output`.
///
/// # Safety
///
/// `headers` lends readable bytes; `signature_output` and `output_headers` (aligned) are writable
/// and separated from `headers` and each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_headers_decode(
    headers: Slice,
    signature_output: MutSlice,
    output_headers: Option<NonNull<BtauthDecodedHeaders>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { headers_decode(headers, signature_output, output_headers) })
}

/// Verifies decoded `btauth/1` `*headers` against server-trusted `*request`.
///
/// Uses caller `scratch` (which is wiped) and writes the required scratch size to
/// `output_scratch_required` on `BT_STATUS_OK` or `BT_STATUS_INSUFFICIENT_SCRATCH`.
///
/// # Safety
///
/// `request` and `headers` (aligned) and every slice they reference are readable; `scratch` and
/// `output_scratch_required` are writable and separated from every input and each other.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_btauth_request_verify(
    request: Option<NonNull<BtauthVerifyRequest>>,
    headers: Option<NonNull<BtauthDecodedHeaders>>,
    scratch: Scratch,
    output_scratch_required: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        request_verify(request, headers, scratch, output_scratch_required)
    })
}

/// The status of a payload or headers that do not encode.
const fn encode_status(failure: EncodeError) -> Status {
    match failure {
        EncodeError::InvalidAddress(_)
        | EncodeError::LengthOverflow
        | EncodeError::MalformedLine
        | EncodeError::UnexpectedLineBreak => Status::InvalidArgument,
        EncodeError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

/// Admits the receiver's slice after its own extent and returns its bytes when present.
///
/// # Safety
///
/// `receiver`, when not null, is a readable slice of readable memory.
unsafe fn receiver_bytes<'call>(
    receiver: Option<NonNull<Slice>>,
    writable: &[Extent],
    separated: Separated,
) -> Result<(Option<&'call [u8]>, Separated), Status> {
    let Some(pointer) = receiver else { return Ok((None, separated)) };
    let pointer = slice::aligned(Some(pointer)).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted aligned, separated from writable buffers, and readable.
    let lent = unsafe { pointer.read() };
    let separated = admission::check_one_borrowed(writable, lent.extent(), separated)?;
    // SAFETY: the caller lends the receiver's bytes for the call.
    Ok((Some(unsafe { admission::input(lent) }?), separated))
}

/// The payload exports of `scheme` with `?`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_payload_ed25519_encode`].
// reason: 1 shared implementation across the 4 btauth payload exports on Cortex-M33.
#[inline(never)]
unsafe fn payload(
    scheme: SignatureScheme,
    request: Option<NonNull<BtauthRequest>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let request = slice::aligned(request).map_err(Status::pointer)?;
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::validate_writable(&writable)?;
    let separated =
        admission::check_one_borrowed(&writable, Extent::pointee(Some(request)), separated)?;
    // SAFETY: `request` is admitted aligned, separated from writable buffers, and readable.
    let fields = unsafe { request.read() };
    let lent = [
        fields.method.extent(),
        fields.target.extent(),
        fields.body.extent(),
        fields.sender.extent(),
        Extent::pointee(fields.receiver),
    ];
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: the caller lends the receiver and its bytes for the call.
    let (receiver, separated) = unsafe { receiver_bytes(fields.receiver, &writable, separated) }?;
    let output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the caller lends the text fields for the call.
    let method = unsafe { admission::input(fields.method) }?;
    // SAFETY: as above.
    let target = unsafe { admission::input(fields.target) }?;
    // SAFETY: as above.
    let body = unsafe { admission::input(fields.body) }?;
    // SAFETY: as above.
    let sender = unsafe { admission::input(fields.sender) }?;
    let encoded =
        Payload { scheme, method, target, body, nonce_ns: fields.nonce_ns, sender, receiver };
    let plan = encoded.measure().map_err(encode_status)?;
    let needed = plan.len();
    if output.output.len < needed {
        // SAFETY: the out-parameter is admitted and separated from the other buffers.
        unsafe { admission::put(output.written, needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller lends `output.out` exclusively, separated from every input, and it holds
    // `needed` bytes.
    let target_bytes =
        unsafe { admission::output_zeroed(output.output, needed, output.separated) }?;
    let fits = plan.write(target_bytes).is_some();
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(output.written, needed) };
    if fits { Ok(()) } else { Err(Status::OutputTooSmall) }
}

/// The classical headers exports of `scheme` with `?`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_headers_ed25519_encode`].
// reason: 1 shared implementation across the 2 classical btauth header exports on Cortex-M33.
#[inline(never)]
unsafe fn headers(
    scheme: SignatureScheme,
    nonce_ns: u64,
    sender: Slice,
    receiver: Option<NonNull<Slice>>,
    signature: Option<NonNull<[u8; btauth::SIGNATURE_BYTES]>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(
        &writable,
        &[sender.extent(), Extent::pointee(receiver)],
        separated,
    )?;
    // SAFETY: the caller lends the receiver and its bytes for the call.
    let (receiver, separated) = unsafe { receiver_bytes(receiver, &writable, separated) }?;
    let separated =
        admission::check_one_borrowed(&writable, Extent::pointee(Some(signature)), separated)?;
    let output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the caller lends the sender for the call.
    let sender = unsafe { admission::input(sender) }?;
    // SAFETY: the signature is admitted, readable and separated from the outputs; it has
    // alignment one, and any bytes are a signature.
    let signature = unsafe { signature.as_ref() };
    let encoded = Headers { scheme, nonce_ns, sender, receiver, signature };
    let plan = encoded.measure().map_err(encode_status)?;
    let needed = plan.len();
    if output.output.len < needed {
        // SAFETY: the out-parameter is admitted and separated from the other buffers.
        unsafe { admission::put(output.written, needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller lends `output.out` exclusively, separated from every input, and it holds
    // `needed` bytes.
    let target_bytes =
        unsafe { admission::output_zeroed(output.output, needed, output.separated) }?;
    let fits = plan.write(target_bytes).is_some();
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(output.written, needed) };
    if fits { Ok(()) } else { Err(Status::OutputTooSmall) }
}

/// Parses a `BT_RPC_BTAUTH_SCHEME_*` tag.
const fn parse_scheme(tag: u32) -> Option<SignatureScheme> {
    match tag {
        BTAUTH_SCHEME_ED25519 => Some(SignatureScheme::Ed25519),
        BTAUTH_SCHEME_SR25519 => Some(SignatureScheme::Sr25519),
        BTAUTH_SCHEME_HASHED_SR25519 => Some(SignatureScheme::Hashed),
        BTAUTH_SCHEME_HASHED_ED25519 => Some(SignatureScheme::HashedEd25519),
        _ => None,
    }
}

/// Returns the `BT_RPC_BTAUTH_SCHEME_*` tag for `scheme`.
const fn scheme_tag(scheme: SignatureScheme) -> u32 {
    match scheme {
        SignatureScheme::Ed25519 => BTAUTH_SCHEME_ED25519,
        SignatureScheme::Sr25519 => BTAUTH_SCHEME_SR25519,
        SignatureScheme::Hashed => BTAUTH_SCHEME_HASHED_SR25519,
        SignatureScheme::HashedEd25519 => BTAUTH_SCHEME_HASHED_ED25519,
    }
}

/// Maps `btauth::DecodeError` to C API statuses.
const fn decode_status(failure: DecodeError) -> Status {
    match failure {
        DecodeError::OutputTooSmall => Status::OutputTooSmall,
        DecodeError::DuplicateHeader
        | DecodeError::InvalidAddress(_)
        | DecodeError::InvalidScheme(_)
        | DecodeError::MalformedHeader
        | DecodeError::MalformedNonce
        | DecodeError::MalformedSignature
        | DecodeError::MissingNonce
        | DecodeError::MissingSender
        | DecodeError::MissingSignature
        | DecodeError::MissingVersion
        | DecodeError::SignatureLengthMismatch
        | DecodeError::UnsupportedVersion => Status::RpcInvalidEnvelope,
    }
}

/// Maps `btauth::EnvelopeError` to C API statuses.
const fn envelope_status(failure: EnvelopeError) -> Status {
    match failure {
        EnvelopeError::InvalidCommitment
        | EnvelopeError::InvalidGeneration
        | EnvelopeError::UnsupportedScheme => Status::InvalidArgument,
        EnvelopeError::CommitmentMismatch => Status::CryptoVerificationFailed,
    }
}

/// Maps `btauth::VerifyError` to C API statuses.
const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::ScratchTooSmall => Status::InsufficientScratch,
        VerifyError::InvalidPayload(encode_failure) => encode_status(encode_failure),
        VerifyError::InvalidEd25519(_)
        | VerifyError::InvalidSr25519(_)
        | VerifyError::MalformedEnvelope
        | VerifyError::UnsupportedEnvelopeVersion => Status::CryptoMalformed,
        VerifyError::AccountMismatch
        | VerifyError::CommitmentMismatch
        | VerifyError::ReceiverMismatch
        | VerifyError::SchemeMismatch
        | VerifyError::SignatureMismatch => Status::CryptoVerificationFailed,
    }
}

/// Encodes `btauth/1` headers for a hashed `scheme` (`Hashed` or `HashedEd25519`).
///
/// # Safety
///
/// As [`bt_rpc_btauth_headers_hashed_encode`].
// reason: 1 shared implementation across the 2 hashed btauth header exports on Cortex-M33.
#[inline(never)]
unsafe fn hashed_headers(
    scheme: SignatureScheme,
    nonce_ns: u64,
    sender: Slice,
    receiver: Option<NonNull<Slice>>,
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let envelope = admission::admitted(envelope)?;
    let writable = [output.extent(), Extent::pointee(output_written)];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(
        &writable,
        &[sender.extent(), Extent::pointee(receiver)],
        separated,
    )?;
    // SAFETY: the caller lends the receiver and its bytes for the call.
    let (receiver, separated) = unsafe { receiver_bytes(receiver, &writable, separated) }?;
    let separated =
        admission::check_one_borrowed(&writable, Extent::pointee(Some(envelope)), separated)?;
    let output = crate::rpc::request_output(output, output_written, separated)?;
    // SAFETY: the caller lends the sender for the call.
    let sender = unsafe { admission::input(sender) }?;
    // SAFETY: `envelope` is admitted, readable, and separated from outputs; alignment is 1.
    let HashedMessageEnvelope { bytes: env_bytes } = unsafe { envelope.as_ref() };
    let signature = Signature::decode(scheme, env_bytes).ok_or(Status::InvalidArgument)?;
    let encoded = SignedHeaders { nonce_ns, sender, receiver, signature };
    let plan = encoded.measure().map_err(encode_status)?;
    let needed = plan.len();
    if output.output.len < needed {
        // SAFETY: `output.written` is admitted and separated from every buffer.
        unsafe { admission::put(output.written, needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `output.output` is exclusively lent, separated, and holds `needed` bytes.
    let target_bytes =
        unsafe { admission::output_zeroed(output.output, needed, output.separated) }?;
    let fits = plan.write(target_bytes).is_some();
    // SAFETY: `output.written` is admitted and separated from every buffer.
    unsafe { admission::put(output.written, needed) };
    if fits { Ok(()) } else { Err(Status::OutputTooSmall) }
}

/// [`bt_rpc_btauth_hashed_envelope_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_hashed_envelope_encode`].
unsafe fn hashed_envelope_encode(
    input: Option<NonNull<BtauthHashedEnvelopeInput>>,
    output_envelope: Option<NonNull<HashedMessageEnvelope>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let input = slice::aligned(input).map_err(Status::pointer)?;
    let output_envelope = admission::admitted(output_envelope)?;
    let output_account = admission::admitted(output_account_id)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_envelope)), Extent::pointee(Some(output_account))],
        [Extent::pointee(Some(input))],
    )?;
    // SAFETY: `input` is admitted aligned and separated from writable buffers.
    let raw = unsafe { input.as_ref() };
    let scheme = parse_scheme(raw.scheme).ok_or(Status::InvalidArgument)?;
    let core_input = HashedEnvelopeInput {
        scheme,
        generation: raw.generation,
        initial_commitment: &raw.initial_commitment.bytes,
        public_key: &raw.public_key,
        signature: &raw.signature,
    };
    let mut envelope = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let account =
        btauth::encode_hashed_envelope(&core_input, &mut envelope).map_err(envelope_status)?;
    // SAFETY: outputs are admitted and separated; written only on Ok.
    unsafe { admission::put(output_envelope, HashedMessageEnvelope { bytes: envelope }) };
    // SAFETY: as above.
    unsafe { admission::put(output_account, AccountId32 { bytes: account }) };
    Ok(())
}

/// [`bt_rpc_btauth_headers_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_headers_decode`].
unsafe fn headers_decode(
    headers: Slice,
    signature_output: MutSlice,
    output_headers: Option<NonNull<BtauthDecodedHeaders>>,
) -> Result<(), Status> {
    let mut output = slice::aligned(output_headers).map_err(Status::pointer)?;
    let writable = [signature_output.extent(), Extent::pointee(Some(output))];
    let separated = admission::separate_slices(&writable, &[headers.extent()])?;
    // SAFETY: `headers` is admitted and separated from writable buffers.
    let input_bytes = unsafe { admission::input(headers) }?;
    let mut staging = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(input_bytes, &mut staging).map_err(decode_status)?;
    let sig_bytes = decoded.signature.as_bytes();
    if signature_output.len < sig_bytes.len() {
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `signature_output` is validated writable, separated, and holds `sig_bytes.len()` bytes.
    let sig_room =
        unsafe { admission::output_zeroed(signature_output, sig_bytes.len(), separated) }?;
    // reason: `sig_room` has exact length `sig_bytes.len()`.
    for (slot, byte) in sig_room.iter_mut().zip(sig_bytes.iter()) {
        *slot = *byte;
    }
    let (receiver_slice, has_receiver) = match decoded.receiver {
        Some(bytes) => (Slice { ptr: bytes.as_ptr(), len: bytes.len() }, 1_u8),
        None => (Slice { ptr: core::ptr::null(), len: 0 }, 0_u8),
    };
    // SAFETY: `output` is admitted aligned and separated; zeroing initializes trailing padding
    // before writing fields individually so no uninitialized padding crosses FFI.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: `output` is now initialized, aligned, and exclusively lent.
    let target = unsafe { output.as_mut() };
    target.nonce_ns = decoded.nonce_ns;
    target.sender = Slice { ptr: decoded.sender.as_ptr(), len: decoded.sender.len() };
    target.receiver = receiver_slice;
    target.signature = Slice { ptr: sig_room.as_ptr(), len: sig_room.len() };
    target.scheme = scheme_tag(decoded.signature.scheme());
    target.has_receiver = has_receiver;
    Ok(())
}

/// [`bt_rpc_btauth_request_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_btauth_request_verify`].
unsafe fn request_verify(
    request: Option<NonNull<BtauthVerifyRequest>>,
    headers: Option<NonNull<BtauthDecodedHeaders>>,
    scratch: Scratch,
    output_scratch_required: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let request_ptr = slice::aligned(request).map_err(Status::pointer)?;
    let headers_ptr = slice::aligned(headers).map_err(Status::pointer)?;
    let required_out = admission::admitted(output_scratch_required)?;
    let writable = [scratch.extent(), Extent::pointee(Some(required_out))];
    let separated = admission::separate_slices(
        &writable,
        &[Extent::pointee(Some(request_ptr)), Extent::pointee(Some(headers_ptr))],
    )?;
    // SAFETY: `request_ptr` and `headers_ptr` are admitted aligned and separated from writable.
    let request_value = unsafe { request_ptr.as_ref() };
    // SAFETY: as above.
    let headers_value = unsafe { headers_ptr.as_ref() };
    let receiver_extent = if headers_value.has_receiver == 0 {
        Extent::pointee::<u8>(None)
    } else if headers_value.has_receiver == 1 {
        headers_value.receiver.extent()
    } else {
        return Err(Status::InvalidArgument);
    };
    let separated = admission::check_borrowed_slices(
        &writable,
        &[
            request_value.method.extent(),
            request_value.target.extent(),
            request_value.body.extent(),
            request_value.server_hotkey.extent(),
            headers_value.sender.extent(),
            receiver_extent,
            headers_value.signature.extent(),
        ],
        separated,
    )?;
    let expected_scheme =
        parse_scheme(request_value.expected_scheme).ok_or(Status::InvalidArgument)?;
    let header_scheme = parse_scheme(headers_value.scheme).ok_or(Status::InvalidArgument)?;
    // SAFETY: all input slices were admitted and separated from writable buffers.
    let method = unsafe { admission::input(request_value.method) }?;
    // SAFETY: as above.
    let target = unsafe { admission::input(request_value.target) }?;
    // SAFETY: as above.
    let body = unsafe { admission::input(request_value.body) }?;
    // SAFETY: as above.
    let server_hotkey = unsafe { admission::input(request_value.server_hotkey) }?;
    // SAFETY: as above.
    let sender = unsafe { admission::input(headers_value.sender) }?;
    let receiver = if headers_value.has_receiver == 1 {
        // SAFETY: `headers_value.receiver` was admitted and separated from writable buffers.
        Some(unsafe { admission::input(headers_value.receiver) }?)
    } else {
        None
    };
    // SAFETY: as above.
    let sig_bytes = unsafe { admission::input(headers_value.signature) }?;
    let signature = Signature::decode(header_scheme, sig_bytes).ok_or(Status::CryptoMalformed)?;
    let receiver_policy = match request_value.receiver_policy {
        BTAUTH_RECEIVER_REQUIRED => ReceiverPolicy::Required(server_hotkey),
        BTAUTH_RECEIVER_OPTIONAL => ReceiverPolicy::Optional(server_hotkey),
        _ => return Err(Status::InvalidArgument),
    };
    let verify_req = VerifyRequest { expected_scheme, method, target, body, receiver_policy };
    let decoded = DecodedHeaders { nonce_ns: headers_value.nonce_ns, sender, receiver, signature };
    let needed =
        btauth::verify_request_scratch_len(&verify_req, &decoded).map_err(verify_status)?;
    if scratch.len < needed {
        // SAFETY: `required_out` is admitted and separated from every buffer.
        unsafe { admission::put(required_out, needed) };
        return Err(Status::InsufficientScratch);
    }
    let scratch_slice = MutSlice { ptr: scratch.ptr, len: scratch.len };
    // SAFETY: `scratch` is validated writable, separated, and holds at least `needed` bytes.
    let room = unsafe { admission::output_zeroed(scratch_slice, needed, separated) }?;
    btauth::verify_request(&verify_req, &decoded, room).map_err(verify_status)?;
    // SAFETY: `required_out` is admitted and separated from every buffer; written only on Ok
    // (or InsufficientScratch above).
    unsafe { admission::put(required_out, needed) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::mem;

    use super::*;
    use crate::crypto::ed25519::{self, Ed25519PublicKey, Ed25519Seed};
    use crate::crypto::ss58;

    const fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    fn build_signed_ed25519_headers() -> ([u8; 64], usize, [u8; 512], usize, usize) {
        let seed = Ed25519Seed { bytes: [0x21; 32] };
        let mut pk = Ed25519PublicKey { bytes: [0; 32] };
        // SAFETY: buffers are distinct.
        let pk_st = unsafe {
            ed25519::bt_crypto_ed25519_public_key_derive(
                Some(NonNull::from(&seed)),
                Some(NonNull::from(&mut pk)),
            )
        };
        assert_eq!(pk_st, Status::Ok);
        let acct = AccountId32 { bytes: pk.bytes };
        let mut ss58_buf = [0_u8; 64];
        let mut ss58_len = 0_usize;
        // SAFETY: buffers are distinct.
        let ss58_st = unsafe {
            ss58::bt_crypto_ss58_encode(
                Some(NonNull::from(&acct)),
                42,
                MutSlice { ptr: ss58_buf.as_mut_ptr(), len: ss58_buf.len() },
                Some(NonNull::from(&mut ss58_len)),
            )
        };
        assert_eq!(ss58_st, Status::Ok);
        let sender = &ss58_buf[..ss58_len];
        let request = BtauthRequest {
            method: lent(b"POST"),
            target: lent(b"/test"),
            body: lent(b"payload"),
            nonce_ns: 123,
            sender: lent(sender),
            receiver: None,
        };
        let mut payload_buf = [0_u8; 256];
        let mut payload_len = 0_usize;
        // SAFETY: buffers are distinct.
        let pl_st = unsafe {
            bt_rpc_btauth_payload_ed25519_encode(
                Some(NonNull::from(&request)),
                MutSlice { ptr: payload_buf.as_mut_ptr(), len: payload_buf.len() },
                Some(NonNull::from(&mut payload_len)),
            )
        };
        assert_eq!(pl_st, Status::Ok);
        let mut sig = Ed25519Signature { bytes: [0; 64] };
        // SAFETY: buffers are distinct.
        let sig_st = unsafe {
            ed25519::bt_crypto_ed25519_sign(
                Some(NonNull::from(&seed)),
                lent(&payload_buf[..payload_len]),
                Some(NonNull::from(&mut sig)),
            )
        };
        assert_eq!(sig_st, Status::Ok);
        let mut hdr_buf = [0_u8; 512];
        let mut hdr_len = 0_usize;
        // SAFETY: buffers are distinct.
        let hdr_st = unsafe {
            bt_rpc_btauth_headers_ed25519_encode(
                123,
                lent(sender),
                None,
                Some(NonNull::from(&sig)),
                MutSlice { ptr: hdr_buf.as_mut_ptr(), len: hdr_buf.len() },
                Some(NonNull::from(&mut hdr_len)),
            )
        };
        assert_eq!(hdr_st, Status::Ok);
        (ss58_buf, ss58_len, hdr_buf, hdr_len, payload_len)
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
    fn btauth_decode_and_verify_accept_uninit_outputs_and_report_short_scratch() {
        let (ss58_buf, ss58_len, hdr_buf, hdr_len, payload_len) = build_signed_ed25519_headers();
        let sender = &ss58_buf[..ss58_len];
        let mut sig_out = [mem::MaybeUninit::<u8>::uninit(); btauth::HASHED_SIGNATURE_BYTES];
        let mut decoded_uninit = mem::MaybeUninit::<BtauthDecodedHeaders>::uninit();
        // SAFETY: buffers are distinct.
        let dec_st = unsafe {
            bt_rpc_btauth_headers_decode(
                lent(&hdr_buf[..hdr_len]),
                MutSlice { ptr: sig_out.as_mut_ptr().cast(), len: sig_out.len() },
                NonNull::new(decoded_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(dec_st, Status::Ok);
        // SAFETY: initialized above.
        let decoded = unsafe { decoded_uninit.assume_init() };
        assert_eq!(decoded.scheme, BTAUTH_SCHEME_ED25519);
        assert_eq!(decoded.nonce_ns, 123);

        let verify_req = BtauthVerifyRequest {
            method: lent(b"POST"),
            target: lent(b"/test"),
            body: lent(b"payload"),
            server_hotkey: lent(sender),
            expected_scheme: BTAUTH_SCHEME_ED25519,
            receiver_policy: BTAUTH_RECEIVER_OPTIONAL,
        };
        let mut short_scratch = [mem::MaybeUninit::<u8>::uninit(); 16];
        let mut required_uninit = mem::MaybeUninit::<usize>::uninit();
        // SAFETY: buffers are distinct.
        let short_st = unsafe {
            bt_rpc_btauth_request_verify(
                Some(NonNull::from(&verify_req)),
                Some(NonNull::from(&decoded)),
                Scratch { ptr: short_scratch.as_mut_ptr().cast(), len: short_scratch.len() },
                NonNull::new(required_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(short_st, Status::InsufficientScratch);
        // SAFETY: initialized on InsufficientScratch.
        let required = unsafe { required_uninit.assume_init() };
        assert_eq!(required, payload_len);

        let mut scratch = [mem::MaybeUninit::<u8>::uninit(); 256];
        let tampered_req = BtauthVerifyRequest { body: lent(b"tampered"), ..verify_req };
        let mut untouched = 0x5A5A_usize;
        // SAFETY: buffers are distinct; verification failure must not overwrite `untouched`.
        let bad_st = unsafe {
            bt_rpc_btauth_request_verify(
                Some(NonNull::from(&tampered_req)),
                Some(NonNull::from(&decoded)),
                Scratch { ptr: scratch.as_mut_ptr().cast(), len: scratch.len() },
                Some(NonNull::from(&mut untouched)),
            )
        };
        assert_eq!((bad_st, untouched), (Status::CryptoVerificationFailed, 0x5A5A));

        // SAFETY: buffers are distinct.
        let ok_st = unsafe {
            bt_rpc_btauth_request_verify(
                Some(NonNull::from(&verify_req)),
                Some(NonNull::from(&decoded)),
                Scratch { ptr: scratch.as_mut_ptr().cast(), len: scratch.len() },
                NonNull::new(required_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(ok_st, Status::Ok);
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
    fn btauth_envelope_encode_and_verify_ignore_uninit_inactive_fields() {
        let mut raw_input = mem::MaybeUninit::<BtauthHashedEnvelopeInput>::uninit();
        let input_ptr = raw_input.as_mut_ptr();
        let pk = [0x22_u8; btauth::ACCOUNT_BYTES];
        let sig = [0x33_u8; btauth::SIGNATURE_BYTES];
        let mut commit = HashedCommitment { bytes: [0; 32] };
        // SAFETY: buffers are distinct.
        let c_st = unsafe {
            crate::subtensor::authorization::hashed::bt_subtensor_hashed_v1_commitment(
                3,
                Some(NonNull::from(&pk)),
                Some(NonNull::from(&mut commit)),
            )
        };
        assert_eq!(c_st, Status::Ok);
        // SAFETY: initializes active fields while leaving trailing padding uninitialized.
        unsafe {
            admission::tests::write_field(
                input_ptr,
                mem::offset_of!(BtauthHashedEnvelopeInput, generation),
                &1_u64,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                input_ptr,
                mem::offset_of!(BtauthHashedEnvelopeInput, initial_commitment),
                &commit,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                input_ptr,
                mem::offset_of!(BtauthHashedEnvelopeInput, public_key),
                &pk,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                input_ptr,
                mem::offset_of!(BtauthHashedEnvelopeInput, signature),
                &sig,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                input_ptr,
                mem::offset_of!(BtauthHashedEnvelopeInput, scheme),
                &BTAUTH_SCHEME_HASHED_ED25519,
            );
        }
        let mut envelope = mem::MaybeUninit::<HashedMessageEnvelope>::uninit();
        let mut account = mem::MaybeUninit::<AccountId32>::uninit();
        // SAFETY: active fields of `raw_input` are initialized; outputs are distinct.
        let env_st = unsafe {
            bt_rpc_btauth_hashed_envelope_encode(
                NonNull::new(input_ptr),
                NonNull::new(envelope.as_mut_ptr()),
                NonNull::new(account.as_mut_ptr()),
            )
        };
        assert_eq!(env_st, Status::Ok);
        assert_verify_ignores_uninit_receiver_and_padding();
    }

    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
    fn assert_verify_ignores_uninit_receiver_and_padding() {
        let (ss58_buf, ss58_len, hdr_buf, hdr_len, _) = build_signed_ed25519_headers();
        let sender = &ss58_buf[..ss58_len];
        let mut sig_out = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
        let mut decoded_uninit = mem::MaybeUninit::<BtauthDecodedHeaders>::uninit();
        // SAFETY: buffers are distinct.
        let dec_st = unsafe {
            bt_rpc_btauth_headers_decode(
                lent(&hdr_buf[..hdr_len]),
                MutSlice { ptr: sig_out.as_mut_ptr(), len: sig_out.len() },
                NonNull::new(decoded_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(dec_st, Status::Ok);
        // SAFETY: initialized above.
        let decoded = unsafe { decoded_uninit.assume_init() };
        let mut partial = mem::MaybeUninit::<BtauthDecodedHeaders>::uninit();
        let hdr_ptr = partial.as_mut_ptr();
        // SAFETY: initializes active fields while leaving `receiver` and trailing padding uninit.
        unsafe {
            admission::tests::write_field(
                hdr_ptr,
                mem::offset_of!(BtauthDecodedHeaders, nonce_ns),
                &decoded.nonce_ns,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                hdr_ptr,
                mem::offset_of!(BtauthDecodedHeaders, sender),
                &decoded.sender,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                hdr_ptr,
                mem::offset_of!(BtauthDecodedHeaders, signature),
                &decoded.signature,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                hdr_ptr,
                mem::offset_of!(BtauthDecodedHeaders, scheme),
                &decoded.scheme,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                hdr_ptr,
                mem::offset_of!(BtauthDecodedHeaders, has_receiver),
                &0_u8,
            );
        }
        let verify_req = BtauthVerifyRequest {
            method: lent(b"POST"),
            target: lent(b"/test"),
            body: lent(b"payload"),
            server_hotkey: lent(sender),
            expected_scheme: BTAUTH_SCHEME_ED25519,
            receiver_policy: BTAUTH_RECEIVER_OPTIONAL,
        };
        let mut scratch = [0_u8; 256];
        let mut required = 0_usize;
        // SAFETY: active fields of `partial` are initialized; buffers are distinct.
        let verify_st = unsafe {
            bt_rpc_btauth_request_verify(
                Some(NonNull::from(&verify_req)),
                NonNull::new(hdr_ptr),
                Scratch { ptr: scratch.as_mut_ptr(), len: scratch.len() },
                Some(NonNull::from(&mut required)),
            )
        };
        assert_eq!(verify_st, Status::Ok);
    }
}
