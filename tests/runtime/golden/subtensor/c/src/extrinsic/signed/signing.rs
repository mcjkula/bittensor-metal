//! The generated C extrinsic signers.

use core::ptr::NonNull;

use c::crypto::ecdsa::EcdsaPrivateKey;
use c::crypto::ed25519::Ed25519Seed;
use c::crypto::sr25519::{Sr25519Keypair, Sr25519SigningEntropy};
use c::range::{self, Extent, Lending};
use c::runtime::signers;
use c::slice::{self, MutSlice};
use c::status::Status;
use crypto::{hash, ss58};
use runtime::extrinsic::message::{self, ExtensionValues};
use runtime::extrinsic::signed::{MultiSignature, PartsError, Signer};
use runtime::extrinsic::{self, SigningScheme};
use runtime_interface::input::{self, EncodeError};
use zeroize::Zeroizing;

use crate::extrinsic::call::{self, Encoder};
use crate::extrinsic::signed::{self, TransactionExtensions};

/// The C buffers a generated signer reads.
#[derive(Debug)]
struct Inputs<Secret> {
    /// The transaction extensions.
    extensions: Option<NonNull<TransactionExtensions>>,
    /// The pointer to the outer call.
    call: Option<NonNull<u8>>,
    /// The signing key.
    secret: Option<NonNull<Secret>>,
    /// The entropy for an sr25519 signature.
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
}
/// The admitted encoding of the transaction extensions and lengths of the payload.
struct Payload<'bytes> {
    /// The transaction's explicit and implicit extensions.
    extensions: ExtensionValues<'bytes>,
    /// The measured length of the call encoding.
    call_len: usize,
    /// The total length of the call and the extensions.
    len: usize,
}
/// Checks and signs the selected call and extensions, then publishes the extrinsic.
///
/// # Safety
///
/// The caller lends the selected fields, every object they reference, the key and entropy, and
/// the writable buffers for the call.
unsafe fn sign<
    const N: usize,
    Secret,
    I: FnOnce(
        &Secret,
        Option<&Sr25519SigningEntropy>,
        &[u8],
        &mut [u8; ss58::ACCOUNT_ID_BYTES],
        &mut [u8; N],
    ) -> Result<(), Status>,
    S: for<'bytes> FnOnce(&'bytes [u8; N]) -> MultiSignature<'bytes>,
>(
    inputs: &Inputs<Secret>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    scheme: SigningScheme,
    tags: [u8; 2],
    identity: I,
    signature: S,
) -> Result<(), Status> {
    let extensions = if size_of::<TransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        slice::unaligned(inputs.extensions).map_err(Status::pointer)?
    };
    let call = slice::unaligned(inputs.call).map_err(Status::pointer)?;
    let secret = slice::unaligned(inputs.secret).map_err(Status::pointer)?;
    let entropy = admit_entropy(scheme, inputs.entropy)?;
    let output_extent = output.extent();
    let _: Option<_> = output_extent.range().map_err(Status::extent)?;
    let written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let length = Extent::pointee(Some(written));
    let separated = range::admit(
        [output_extent, length],
        [
            Extent::pointee(Some(extensions)),
            Extent::elements(call.as_ptr().cast_const(), call::CALL_BYTES),
            Extent::pointee(Some(secret)),
            Extent::pointee(entropy),
        ],
    )
    .map_err(Status::ranges)?;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending =
        Lending::new(&[output_extent, empty], &[length, empty]).map_err(Status::extent)?;
    // SAFETY: the C input and all selected objects are lent for reads.
    let call_len = unsafe { call_encoded_len(call.as_ptr(), &mut lending) }?;
    let mut explicit_storage = Zeroizing::new([0; signed::EXTENSION_BYTES]);
    let mut implicit_storage = Zeroizing::new([0; IMPLICIT_BYTES]);
    // SAFETY: the caller initializes the explicit extension values.
    let explicit_len =
        unsafe { signed::encode_extensions(extensions.as_ptr(), &mut explicit_storage) }
            .map_err(signed::encode_status)?;
    // SAFETY: the caller initializes the implicit extension values.
    let implicit_len = unsafe { encode_implicit(extensions.as_ptr(), &mut implicit_storage) }
        .map_err(signed::encode_status)?;
    let len = message::payload_len(call_len, explicit_len, implicit_len)
        .ok_or(Status::InvalidArgument)?;
    let required = extrinsic::signed::encoded_len(scheme, explicit_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SAFETY: the length pointer is admitted and separated from each input.
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let explicit = explicit_storage.get(..explicit_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let implicit = implicit_storage.get(..implicit_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let payload = Payload { extensions: ExtensionValues { explicit, implicit }, call_len, len };
    let mut direct = Zeroizing::new([0; extrinsic::MAX_SIGNING_MESSAGE_BYTES]);
    let mut digest = Zeroizing::new([0; hash::BLAKE2_256_BYTES]);
    // SAFETY: the measured call is still immutable and every read is admitted.
    let message = unsafe { message(call.as_ptr(), &payload, &mut direct, &mut digest) }?;
    let mut account = Zeroizing::new([0; ss58::ACCOUNT_ID_BYTES]);
    let mut bytes = Zeroizing::new([0; N]);
    // SAFETY: the private callers use only the three admitted byte-aligned key types.
    let key = unsafe { secret.as_ref() };
    // SAFETY: admitted entropy is initialized, byte-aligned, and remains lent.
    let random = entropy.map(|pointer| unsafe { pointer.as_ref() });
    identity(key, random, message, &mut account, &mut bytes)?;
    let [address_tag, signature_tag] = tags;
    let signer =
        Signer { address_tag, account_id: &account, signature_tag, signature: signature(&bytes) };
    // SAFETY: admission and the nested input thresholds separate the written prefix.
    let target_bytes =
        unsafe { MutSlice { ptr: output.ptr, len: required }.zeroed_prefix(required, separated) }
            .map_err(Status::extent)?;
    let explicit_mut =
        explicit_storage.get_mut(..explicit_len).ok_or(Status::RuntimeEncodeMismatch)?;
    // SAFETY: the measured call and all its references are still lent.
    unsafe {
        write_signed(&signer, explicit_mut, call_len, len, call.as_ptr(), message, target_bytes)
    }?;
    // SAFETY: admission separated the length slot from all buffers.
    unsafe { written.write_unaligned(required) };
    Ok(())
}
/// Writes the signed framing and the checked call into the admitted output.
///
/// # Safety
///
/// The call remains lent in its measured state. The direct signing message, when used,
/// starts with the exact encoded call.
unsafe fn write_signed(
    signer: &Signer<'_>,
    explicit: &mut [u8],
    call_len: usize,
    len: usize,
    call: *const u8,
    message: &[u8],
    output: &mut [u8],
) -> Result<(), Status> {
    if !message::is_direct(len) {
        // SAFETY: measurement checked the call's fields, extents, and exact encoded length.
        return unsafe { signed::publish(signer, explicit, call, call_len, output) };
    }
    let encoded = message.get(..call_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let _: usize =
        extrinsic::signed::write_parts(signer, explicit, encoded, output).map_err(parts_status)?;
    Ok(())
}
/// Measures the checked call and admits the extents it borrows.
///
/// # Safety
///
/// The caller lends the call, its initialized fields and the objects they reference.
unsafe fn call_encoded_len(call: *const u8, lending: &mut Lending) -> Result<usize, Status> {
    let mut measurer = Encoder::measuring(lending);
    // SAFETY: the selected fields and their references are lent for reads.
    unsafe { call::visit(call, &mut measurer) }.map_err(signed::encode_status)?;
    Ok(measurer.len())
}
/// Writes the direct signing message or hashes the exact encoding of the payload.
///
/// # Safety
///
/// The call remains lent with the extent and exact encoded length already measured.
unsafe fn message<'output>(
    call: *const u8,
    payload: &Payload<'_>,
    direct: &'output mut [u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES],
    digest: &'output mut [u8; hash::BLAKE2_256_BYTES],
) -> Result<&'output [u8], Status> {
    if !message::is_direct(payload.len) {
        let mut hash = Zeroizing::new(hash::blake2b::Blake2b::EMPTY);
        let mut encoder = Encoder::hash(&mut hash);
        // SAFETY: admission and measurement checked the call and all its references.
        unsafe { call::visit(call, &mut encoder) }.map_err(signed::encode_status)?;
        payload.extensions.digest(&mut hash, digest);
        return Ok(digest);
    }
    let message = direct.get_mut(..payload.len).ok_or(Status::RuntimeEncodeMismatch)?;
    let (call_output, rest) =
        message.split_at_mut_checked(payload.call_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let mut encoder = Encoder::write(call_output);
    // SAFETY: admission and measurement checked the call and all its references.
    unsafe { call::visit(call, &mut encoder) }.map_err(signed::encode_status)?;
    let _: usize = payload.extensions.write(rest).ok_or(Status::RuntimeEncodeMismatch)?;
    Ok(message)
}
/// Admits signing entropy when the signing scheme requires it.
fn admit_entropy(
    scheme: SigningScheme,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
) -> Result<Option<NonNull<Sr25519SigningEntropy>>, Status> {
    if scheme == SigningScheme::Sr25519 {
        Ok(Some(slice::unaligned(entropy).map_err(Status::pointer)?))
    } else {
        Ok(None)
    }
}
/// Maps a failed framing operation to its C status.
const fn parts_status(error: PartsError) -> Status {
    match error {
        PartsError::TooLarge => Status::InvalidArgument,
        PartsError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

/// The maximum encoded size of the implicit extensions.
const IMPLICIT_BYTES: usize = 105;

/// Encodes only the implicit extension values.
///
/// # Safety
/// The caller initializes the implicit values and lends every object they reference.
unsafe fn encode_implicit(
    input: *const TransactionExtensions,
    output: &mut [u8; IMPLICIT_BYTES],
) -> Result<usize, EncodeError> {
    let mut rest = output.as_mut_slice();
    rest = input::write_bytes(&runtime_interface::runtime::SPEC_VERSION.to_le_bytes(), rest)?;
    rest =
        input::write_bytes(&runtime_interface::runtime::TRANSACTION_VERSION.to_le_bytes(), rest)?;
    rest = {
        let mut part = [0; 32];
        // SAFETY: the caller initializes the implicit extension carrier.
        let field = unsafe { &raw const (*input).check_genesis };
        // SAFETY: the selected value is initialized and its objects are lent.
        let len =
            unsafe { crate::extensions::check_genesis::Input::encode_implicit(field, &mut part) }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        input::write_bytes(bytes, rest)?
    };
    rest = {
        let mut part = [0; 32];
        // SAFETY: the caller initializes the implicit extension carrier.
        let field = unsafe { &raw const (*input).check_mortality };
        // SAFETY: the selected value is initialized and its objects are lent.
        let len = unsafe {
            crate::extensions::check_mortality::Input::encode_implicit(field, &mut part)
        }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        input::write_bytes(bytes, rest)?
    };
    rest = {
        let mut part = [0; 33];
        // SAFETY: the caller initializes the implicit extension carrier.
        let field = unsafe { &raw const (*input).check_metadata_hash };
        // SAFETY: the selected value is initialized and its objects are lent.
        let len = unsafe {
            crate::extensions::check_metadata_hash::Input::encode_implicit(field, &mut part)
        }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        input::write_bytes(bytes, rest)?
    };
    Ok(IMPLICIT_BYTES.saturating_sub(rest.len()))
}

/// Signs the extrinsic using Ed25519.
///
/// # Safety
/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_ed25519_sign(
    extensions: Option<NonNull<TransactionExtensions>>,
    call: Option<NonNull<u8>>,
    seed: Option<NonNull<Ed25519Seed>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        sign_ed25519(extensions, call, seed, output, output_written)
    })
}

/// Signs the extrinsic using Ed25519.
///
/// # Safety
/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.
unsafe fn sign_ed25519(
    extensions: Option<NonNull<TransactionExtensions>>,
    call: Option<NonNull<u8>>,
    seed: Option<NonNull<Ed25519Seed>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, secret: seed, entropy: None };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        sign(
            &inputs,
            output,
            output_written,
            SigningScheme::Ed25519,
            [0, 0],
            |key, _entropy, message, account, signature| {
                signers::ed25519_identity(key, message, account, signature)
            },
            |bytes| MultiSignature::Ed25519(bytes),
        )
    }
}

/// Signs the extrinsic using Sr25519.
///
/// # Safety
/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_sr25519_sign(
    extensions: Option<NonNull<TransactionExtensions>>,
    call: Option<NonNull<u8>>,
    keypair: Option<NonNull<Sr25519Keypair>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        sign_sr25519(extensions, call, keypair, entropy, output, output_written)
    })
}

/// Signs the extrinsic using Sr25519.
///
/// # Safety
/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.
unsafe fn sign_sr25519(
    extensions: Option<NonNull<TransactionExtensions>>,
    call: Option<NonNull<u8>>,
    keypair: Option<NonNull<Sr25519Keypair>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, secret: keypair, entropy };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        sign(
            &inputs,
            output,
            output_written,
            SigningScheme::Sr25519,
            [0, 1],
            |key, randomness, message, account, signature| {
                signers::sr25519_identity(
                    key,
                    randomness.ok_or(Status::InvalidArgument)?,
                    message,
                    account,
                    signature,
                )
            },
            |bytes| MultiSignature::Sr25519(bytes),
        )
    }
}

/// Signs the extrinsic using Ecdsa.
///
/// # Safety
/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_ecdsa_sign(
    extensions: Option<NonNull<TransactionExtensions>>,
    call: Option<NonNull<u8>>,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        sign_ecdsa(extensions, call, private_key, output, output_written)
    })
}

/// Signs the extrinsic using Ecdsa.
///
/// # Safety
/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.
unsafe fn sign_ecdsa(
    extensions: Option<NonNull<TransactionExtensions>>,
    call: Option<NonNull<u8>>,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, secret: private_key, entropy: None };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        sign(
            &inputs,
            output,
            output_written,
            SigningScheme::Ecdsa,
            [0, 2],
            |key, _entropy, message, account, signature| {
                signers::ecdsa_identity(key, message, account, signature)
            },
            |bytes| MultiSignature::Ecdsa(bytes),
        )
    }
}
