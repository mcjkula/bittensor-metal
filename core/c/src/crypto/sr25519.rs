//! The sr25519 key, derivation, signing and verification exports, and the mirrors of the
//! header's sr25519 carriers.

use core::fmt;
use core::ptr::NonNull;

use crypto::sr25519::{
    self, Keypair, KeypairError, PublicKey, SignError, SignInput, Signature, SoftDeriveError,
};
use crypto::suri::{self, JunctionError, PathError, UriError};
use zeroize::Zeroizing;

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{self, Slice};
use crate::status::Status;

/// A secret mini-secret (`BittensorMetalSr25519MiniSecret`).
#[repr(C)]
pub struct Sr25519MiniSecret {
    /// The secret bytes.
    pub bytes: [u8; sr25519::MINI_SECRET_BYTES],
}

impl fmt::Debug for Sr25519MiniSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sr25519MiniSecret(<redacted>)")
    }
}

/// A secret keypair: scalar, nonce and public key (`BittensorMetalSr25519Keypair`).
#[repr(C)]
pub struct Sr25519Keypair {
    /// The secret scalar, the nonce and the public key.
    pub bytes: [u8; sr25519::KEYPAIR_BYTES],
}

impl fmt::Debug for Sr25519Keypair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sr25519Keypair(<redacted>)")
    }
}

/// Fresh entropy of one signature (`BittensorMetalSr25519SigningEntropy`).
#[repr(C)]
pub struct Sr25519SigningEntropy {
    /// The entropy.
    pub bytes: [u8; sr25519::ENTROPY_BYTES],
}

impl fmt::Debug for Sr25519SigningEntropy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sr25519SigningEntropy(<redacted>)")
    }
}

/// A compressed ristretto255 public key (`BittensorMetalSr25519PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Sr25519PublicKey {
    /// The encoded point.
    pub bytes: [u8; sr25519::KEY_BYTES],
}

/// A schnorrkel signature (`BittensorMetalSr25519Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Sr25519Signature {
    /// The point and the marked scalar.
    pub bytes: [u8; sr25519::SIGNATURE_BYTES],
}

/// A derivation chain code (`BittensorMetalChainCode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ChainCode {
    /// The chain code.
    pub bytes: [u8; sr25519::CHAIN_CODE_BYTES],
}

/// The signing context and message (`BittensorMetalSr25519SignInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Sr25519SignInput {
    /// The signing context.
    pub context: Slice,
    /// The message.
    pub message: Slice,
}

/// The kind of one derivation step.
#[derive(Clone, Copy)]
enum Junction {
    /// A child of the secret scalar.
    Hard,
    /// A child of the public key.
    Soft,
}

const _: () = assert!(
    size_of::<Sr25519MiniSecret>() == sr25519::MINI_SECRET_BYTES
        && size_of::<Sr25519Keypair>() == sr25519::KEYPAIR_BYTES
        && size_of::<Sr25519SigningEntropy>() == sr25519::ENTROPY_BYTES
        && size_of::<Sr25519PublicKey>() == sr25519::KEY_BYTES
        && size_of::<Sr25519Signature>() == sr25519::SIGNATURE_BYTES
        && size_of::<ChainCode>() == sr25519::CHAIN_CODE_BYTES
        && align_of::<Sr25519MiniSecret>() == 1
        && align_of::<Sr25519Keypair>() == 1
        && align_of::<Sr25519SigningEntropy>() == 1
        && align_of::<Sr25519PublicKey>() == 1
        && align_of::<Sr25519Signature>() == 1
        && align_of::<ChainCode>() == 1
        && size_of::<Keypair>() == size_of::<Sr25519Keypair>()
        && align_of::<Keypair>() == align_of::<Sr25519Keypair>()
        && size_of::<Sr25519SignInput>() == 2 * size_of::<Slice>(),
    "sr25519 byte carriers have alignment 1 and match Keypair",
);

/// Validates and borrows the keypair a caller lends as a [`Keypair`] in place without copying
/// secret bytes to the stack.
///
/// # Safety
///
/// `pointer` is valid for reads of the keypair for `'call`, and nothing writes it meanwhile.
pub(crate) unsafe fn lent_keypair<'call>(
    pointer: NonNull<Sr25519Keypair>,
) -> Result<&'call Keypair, Status> {
    // SAFETY: the caller guarantees the read; the carrier needs no alignment.
    let Sr25519Keypair { bytes } = unsafe { pointer.as_ref() };
    let (parts, _) = bytes.as_chunks::<{ sr25519::KEY_BYTES }>();
    let [secret, _, public] = parts else {
        unreachable!("the encoding holds the three parts of 32 bytes")
    };
    let _: &[u8; sr25519::KEY_BYTES] = Keypair::validate(secret, public).map_err(keypair_status)?;
    // SAFETY: `Keypair` is `#[repr(transparent)]` over `[[u8; KEY_BYTES]; 3]` with alignment 1,
    // matching `Sr25519Keypair` (asserted above), and its canonical scalar and public key were
    // validated above.
    Ok(unsafe { pointer.cast::<Keypair>().as_ref() })
}

/// The status for a keypair that fails validation.
const fn keypair_status(failure: KeypairError) -> Status {
    match failure {
        KeypairError::NonCanonical | KeypairError::PublicKeyMismatch => Status::CryptoMalformed,
    }
}

/// Writes `keypair` to the caller's keypair.
///
/// # Safety
///
/// `pointer` is valid for a write of the keypair and separated from every borrowed buffer.
unsafe fn publish(keypair: &Keypair, pointer: NonNull<Sr25519Keypair>) {
    const {
        assert!(
            align_of::<Sr25519Keypair>() == 1
                && size_of::<Sr25519Keypair>() == sr25519::KEYPAIR_BYTES,
            "Sr25519Keypair is a 96-byte alignment-1 carrier",
        );
    }
    // SAFETY: `pointer` is separated from `keypair`, alignment 1, and writable for 96 bytes.
    unsafe {
        core::ptr::copy_nonoverlapping(
            keypair.expose_secret().as_flattened().as_ptr(),
            pointer.as_ptr().cast::<u8>(),
            sr25519::KEYPAIR_BYTES,
        );
    }
}

/// The status for a path that derives no keypair.
const fn path_status(failure: PathError) -> Status {
    match failure {
        PathError::MalformedJunction | PathError::TooLong => Status::InvalidArgument,
        PathError::UnexpectedIdentity => Status::CryptoMalformed,
    }
}

/// The status for a URI that gives no keypair.
const fn uri_status(failure: UriError) -> Status {
    match failure {
        UriError::MissingPhrase
        | UriError::InvalidPassword
        | UriError::InvalidHex
        | UriError::InvalidMnemonic(_) => Status::InvalidArgument,
        UriError::InvalidPath(path) => path_status(path),
    }
}

/// Writes to `out_keypair` the keypair of `mini_secret`.
///
/// # Safety
///
/// `mini_secret`, when not null, is valid for a read; `out_keypair`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keypair_from_mini_secret(mini_secret, out_keypair) })
}

/// [`bittensor_metal_crypto_sr25519_keypair_from_mini_secret`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_keypair_from_mini_secret`].
unsafe fn keypair_from_mini_secret(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Result<(), Status> {
    let secret = admission::admitted(mini_secret)?;
    let mut output = admission::admitted(out_keypair)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(secret))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; the carrier needs no
    // alignment.
    let Sr25519MiniSecret { bytes: mini_secret_bytes } = unsafe { secret.as_ref() };
    // SAFETY: the pointer is admitted, separated from the mini-secret, and the caller guarantees
    // the write; `expand_into` is infallible, so zeroing initializes caller storage before `&mut`.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: the carrier is now initialized, exclusively lent, and needs no alignment.
    let Sr25519Keypair { bytes: encoding } = unsafe { output.as_mut() };
    // Expand directly into caller storage so no extra copy of the keypair remains on the stack.
    Keypair::expand_into(mini_secret_bytes, encoding);
    Ok(())
}

/// Writes to `out_keypair` the keypair of the Substrate secret URI `uri`.
///
/// # Safety
///
/// `uri` describes readable caller memory; `out_keypair`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_keypair_from_uri(
    uri: Slice,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keypair_from_uri(uri, out_keypair) })
}

/// [`bittensor_metal_crypto_sr25519_keypair_from_uri`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_keypair_from_uri`].
unsafe fn keypair_from_uri(
    uri: Slice,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_keypair)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [uri.extent()])?;
    // SAFETY: the caller guarantees `uri` is valid for the call.
    let text = unsafe { admission::input(uri) }?;
    let mut keypair = Keypair::ZERO;
    suri::keypair_from_uri(text, &mut keypair).map_err(uri_status)?;
    // SAFETY: the pointer is admitted, separated from the URI, and the caller guarantees the
    // write.
    unsafe { publish(&keypair, output) };
    Ok(())
}

/// Writes to `out_public_key` the public key of `*keypair`.
///
/// # Safety
///
/// `keypair`, when not null, is valid for a read; `out_public_key`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_public_key(
    keypair: Option<NonNull<Sr25519Keypair>>,
    out_public_key: Option<NonNull<Sr25519PublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key(keypair, out_public_key) })
}

/// [`bittensor_metal_crypto_sr25519_public_key`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_public_key`].
unsafe fn public_key(
    keypair: Option<NonNull<Sr25519Keypair>>,
    out_public_key: Option<NonNull<Sr25519PublicKey>>,
) -> Result<(), Status> {
    let lent = admission::admitted(keypair)?;
    let output = admission::admitted(out_public_key)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(lent))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; the carrier needs no
    // alignment.
    let Sr25519Keypair { bytes: keypair_bytes } = unsafe { lent.as_ref() };
    let &bytes = Keypair::public_key_from_bytes(keypair_bytes).map_err(keypair_status)?;
    // SAFETY: the pointer is admitted, separated from the keypair, and the caller guarantees the
    // write.
    unsafe { admission::put(output, Sr25519PublicKey { bytes }) };
    Ok(())
}

/// Writes to `out_chain_code` the chain code of the junction text `junction`.
///
/// # Safety
///
/// `junction` describes readable caller memory; `out_chain_code`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_junction_chain_code_derive(
    junction: Slice,
    out_chain_code: Option<NonNull<ChainCode>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { junction_chain_code_derive(junction, out_chain_code) })
}

/// [`bittensor_metal_crypto_junction_chain_code_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_junction_chain_code_derive`].
unsafe fn junction_chain_code_derive(
    junction: Slice,
    out_chain_code: Option<NonNull<ChainCode>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_chain_code)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [junction.extent()])?;
    // SAFETY: the caller guarantees `junction` is valid for the call.
    let text = unsafe { admission::input(junction) }?;
    let mut bytes = [0_u8; sr25519::CHAIN_CODE_BYTES];
    suri::junction_chain_code_into(text, &mut bytes).map_err(junction_status)?;
    // SAFETY: the pointer is admitted, separated from the junction, and the caller guarantees the
    // write; the carrier needs no alignment.
    unsafe { admission::put(output, ChainCode { bytes }) };
    Ok(())
}

/// The status for a junction text with no chain code.
const fn junction_status(failure: JunctionError) -> Status {
    match failure {
        JunctionError::TooLong => Status::InvalidArgument,
    }
}

/// Writes to `out_keypair` the keypair `path` derives from `*keypair`.
///
/// # Safety
///
/// `keypair`, when not null, is valid for a read; `path` describes readable caller memory;
/// `out_keypair`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_path_derive(
    keypair: Option<NonNull<Sr25519Keypair>>,
    path: Slice,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { path_derive(keypair, path, out_keypair) })
}

/// [`bittensor_metal_crypto_sr25519_path_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_path_derive`].
unsafe fn path_derive(
    keypair: Option<NonNull<Sr25519Keypair>>,
    path: Slice,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Result<(), Status> {
    let lent = admission::admitted(keypair)?;
    let output = admission::admitted(out_keypair)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(lent)), path.extent()],
    )?;
    // SAFETY: the caller guarantees `path` is valid for the call.
    let text = unsafe { admission::input(path) }?;
    // SAFETY: the pointer is admitted and separated from the output; the caller guarantees reads.
    let parent = unsafe { lent_keypair(lent) }?;
    let mut child = Keypair::ZERO;
    suri::derive_path(parent, text, &mut child).map_err(path_status)?;
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write.
    unsafe { publish(&child, output) };
    Ok(())
}

/// Writes to `out_keypair` the hard child of `*keypair` at `*chain_code`.
///
/// # Safety
///
/// `keypair` and `chain_code`, when not null, are valid for a read; `out_keypair`, when not null,
/// for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_hard_derive(
    keypair: Option<NonNull<Sr25519Keypair>>,
    chain_code: Option<NonNull<ChainCode>>,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive(keypair, chain_code, out_keypair, Junction::Hard) })
}

/// Writes to `out_keypair` the soft child of `*keypair` at `*chain_code`.
///
/// # Safety
///
/// `keypair` and `chain_code`, when not null, are valid for a read; `out_keypair`, when not null,
/// for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_soft_derive(
    keypair: Option<NonNull<Sr25519Keypair>>,
    chain_code: Option<NonNull<ChainCode>>,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive(keypair, chain_code, out_keypair, Junction::Soft) })
}

/// The hard and soft derivation exports with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_hard_derive`].
unsafe fn derive(
    keypair: Option<NonNull<Sr25519Keypair>>,
    chain_code: Option<NonNull<ChainCode>>,
    out_keypair: Option<NonNull<Sr25519Keypair>>,
    junction: Junction,
) -> Result<(), Status> {
    let lent = admission::admitted(keypair)?;
    let code = admission::admitted(chain_code)?;
    let output = admission::admitted(out_keypair)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(lent)), Extent::pointee(Some(code))],
    )?;
    // SAFETY: the pointer is admitted and separated from the output; the caller guarantees reads.
    let parent = unsafe { lent_keypair(lent) }?;
    // SAFETY: the pointer is admitted and separated from the output; the carrier needs no
    // alignment.
    let ChainCode { bytes } = unsafe { code.as_ref() };
    match junction {
        Junction::Hard => {
            // SAFETY: `derive_hard` is infallible and `out` is separated from `parent` and `code`;
            // zeroing initializes caller storage before borrowing it in place as `Keypair`.
            unsafe { output.as_ptr().write_bytes(0, 1) };
            // SAFETY: `Keypair` has the layout and alignment of `Sr25519Keypair` (asserted above)
            // and is now initialized and exclusively lent for the call.
            let target = unsafe { output.cast::<Keypair>().as_mut() };
            parent.derive_hard(bytes, target);
        }
        Junction::Soft => {
            let mut child = Keypair::ZERO;
            let mut child_chain_code = Zeroizing::new([0_u8; sr25519::CHAIN_CODE_BYTES]);
            parent.derive_soft(bytes, &mut child, &mut child_chain_code).map_err(soft_status)?;
            // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees
            // the write.
            unsafe { publish(&child, output) };
        }
    }
    Ok(())
}

/// The status for a soft child that is the identity.
const fn soft_status(failure: SoftDeriveError) -> Status {
    match failure {
        SoftDeriveError::UnexpectedIdentity => Status::CryptoMalformed,
    }
}

/// Writes to `out_signature` the signature of `*keypair` on `*signing` with `*entropy`.
///
/// # Safety
///
/// `keypair` and `entropy`, when not null, are valid for a read, and `signing`, when not null and
/// aligned, for a read of slices that describe readable caller memory; `out_signature`, when not
/// null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_sign(
    keypair: Option<NonNull<Sr25519Keypair>>,
    signing: Option<NonNull<Sr25519SignInput>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    out_signature: Option<NonNull<Sr25519Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign(keypair, signing, entropy, out_signature) })
}

/// [`bittensor_metal_crypto_sr25519_sign`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_sign`].
unsafe fn sign(
    keypair: Option<NonNull<Sr25519Keypair>>,
    signing: Option<NonNull<Sr25519SignInput>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    out_signature: Option<NonNull<Sr25519Signature>>,
) -> Result<(), Status> {
    let lent = admission::admitted(keypair)?;
    let signing = slice::aligned(signing).map_err(Status::pointer)?;
    let fresh = admission::admitted(entropy)?;
    let output = admission::admitted(out_signature)?;
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read.
    let carrier = unsafe { signing.read() };
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [
            Extent::pointee(Some(lent)),
            Extent::pointee(Some(signing)),
            carrier.context.extent(),
            carrier.message.extent(),
            Extent::pointee(Some(fresh)),
        ],
    )?;
    // SAFETY: the caller guarantees the context is valid for the call.
    let context = unsafe { admission::input(carrier.context) }?;
    // SAFETY: the caller guarantees the message is valid for the call.
    let message = unsafe { admission::input(carrier.message) }?;
    // SAFETY: the pointer is admitted and separated from the output; the caller guarantees reads.
    let signer = unsafe { lent_keypair(lent) }?;
    // SAFETY: the pointer is admitted, needs no alignment, and the caller guarantees the read.
    let randomness = unsafe { fresh.as_ref() };
    let mut bytes = [0_u8; sr25519::SIGNATURE_BYTES];
    signer
        .sign(&SignInput { context, message }, &randomness.bytes, &mut bytes)
        .map_err(sign_status)?;
    // SAFETY: the pointer is admitted, separated from every input, and the caller guarantees the
    // write; the carrier needs no alignment.
    unsafe { admission::put(output, Sr25519Signature { bytes }) };
    Ok(())
}

/// The status for a signature that cannot be made.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::TooLong(_) | SignError::UnexpectedIdentity => Status::CryptoMalformed,
    }
}

/// Verifies `*signature` on `*signing` under `*public_key`: `Ok` when it holds,
/// `CryptoVerificationFailed` when it is well formed and does not.
///
/// # Safety
///
/// `signature` and `public_key`, when not null, are valid for a read, and `signing`, when not
/// null and aligned, for a read of slices that describe readable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_sr25519_verify(
    signature: Option<NonNull<Sr25519Signature>>,
    public_key: Option<NonNull<Sr25519PublicKey>>,
    signing: Option<NonNull<Sr25519SignInput>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signature, public_key, signing) })
}

/// [`bittensor_metal_crypto_sr25519_verify`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_sr25519_verify`].
unsafe fn verify(
    signature: Option<NonNull<Sr25519Signature>>,
    public_key: Option<NonNull<Sr25519PublicKey>>,
    signing: Option<NonNull<Sr25519SignInput>>,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    let signing = slice::aligned(signing).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read.
    let carrier = unsafe { signing.read() };
    // SAFETY: the caller guarantees the context is valid for the call.
    let context = unsafe { admission::input(carrier.context) }?;
    // SAFETY: the caller guarantees the message is valid for the call.
    let message = unsafe { admission::input(carrier.message) }?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `Sr25519Signature` has
    // alignment 1.
    let Sr25519Signature { bytes: signature_bytes } = unsafe { signature.as_ref() };
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `Sr25519PublicKey` has
    // alignment 1.
    let Sr25519PublicKey { bytes: public_bytes } = unsafe { public_key.as_ref() };
    let verified = sr25519::verify(
        &Signature { bytes: *signature_bytes },
        &PublicKey { bytes: *public_bytes },
        &SignInput { context, message },
    )
    .map_err(|_malformed| Status::CryptoMalformed)?;
    if verified { Ok(()) } else { Err(Status::CryptoVerificationFailed) }
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use super::*;
    use crate::crypto::words::tests;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    const SUBSTRATE: &[u8] = b"substrate";
    const BITTENSOR: &[u8] = b"bittensor";
    const DEVELOPMENT: &[u8] =
        b"bottom drive obey lake curtain smoke basket hold race lonely fit walk";

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    /// The keypair of the mini-secret of repeated `fill`, through the export.
    fn keypair(fill: u8) -> Sr25519Keypair {
        let mini_secret = Sr25519MiniSecret { bytes: [fill; 32] };
        let mut output = Sr25519Keypair { bytes: [MARKER; 96] };
        // SAFETY: both carriers are valid and distinct.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
                Some(NonNull::from(&mini_secret)),
                Some(NonNull::from(&mut output)),
            )
        };
        assert_eq!(status, Status::Ok);
        output
    }

    fn signing() -> Sr25519SignInput {
        Sr25519SignInput { context: lent(SUBSTRATE), message: lent(BITTENSOR) }
    }

    fn sign_with(
        signer: &Sr25519Keypair,
        signing: Option<NonNull<Sr25519SignInput>>,
        output: &mut Sr25519Signature,
    ) -> Status {
        let entropy = Sr25519SigningEntropy { bytes: [2; 32] };
        // SAFETY: every carrier is valid or null, and the buffers are distinct.
        unsafe {
            bittensor_metal_crypto_sr25519_sign(
                Some(NonNull::from(signer)),
                signing,
                Some(NonNull::from(&entropy)),
                Some(NonNull::from(output)),
            )
        }
    }

    fn verify_with(signature: &Sr25519Signature, public: &Sr25519PublicKey) -> Status {
        let input = signing();
        // SAFETY: every carrier is valid and only read.
        unsafe {
            bittensor_metal_crypto_sr25519_verify(
                Some(NonNull::from(signature)),
                Some(NonNull::from(public)),
                Some(NonNull::from(&input)),
            )
        }
    }

    fn public_of(lent_keypair: &Sr25519Keypair) -> (Status, Sr25519PublicKey) {
        let mut public = Sr25519PublicKey { bytes: [MARKER; 32] };
        // SAFETY: both carriers are valid and distinct.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_public_key(
                Some(NonNull::from(lent_keypair)),
                Some(NonNull::from(&mut public)),
            )
        };
        (status, public)
    }

    fn from_uri(uri: Slice, output: &mut Sr25519Keypair) -> Status {
        // SAFETY: the URI is readable or rejected, and the output is valid for a write.
        unsafe { bittensor_metal_crypto_sr25519_keypair_from_uri(uri, Some(NonNull::from(output))) }
    }

    #[test]
    fn exports_match_the_crate() {
        let signer = keypair(1);
        let mut expected = Keypair::ZERO;
        expected.expand(&[1; 32]);
        assert_eq!(&signer.bytes[..], expected.expose_secret().as_flattened());
        let (status, public) = public_of(&signer);
        assert_eq!((status, public.bytes), (Status::Ok, expected.public_key().bytes));

        let mut signature = Sr25519Signature { bytes: [MARKER; 64] };
        assert_eq!(sign_with(&signer, Some(NonNull::from(&signing())), &mut signature), Status::Ok);
        let mut reference = Signature { bytes: [0; sr25519::SIGNATURE_BYTES] };
        expected
            .sign(
                &SignInput { context: SUBSTRATE, message: BITTENSOR },
                &[2; 32],
                &mut reference.bytes,
            )
            .unwrap();
        assert_eq!(signature.bytes, reference.bytes);
        drop(expected);
        assert_eq!(verify_with(&signature, &public), Status::Ok);
        signature.bytes[0] ^= 1;
        assert_eq!(verify_with(&signature, &public), Status::CryptoVerificationFailed);
    }

    #[test]
    fn verify_rejects_non_canonical_signatures() {
        let signer = keypair(1);
        let (_, public) = public_of(&signer);
        let mut signature = Sr25519Signature { bytes: [MARKER; 64] };
        assert_eq!(sign_with(&signer, Some(NonNull::from(&signing())), &mut signature), Status::Ok);
        signature.bytes[63] &= 0x7F;
        assert_eq!(verify_with(&signature, &public), Status::CryptoMalformed);
        let order_plus_marker = [
            0xED, 0xD3, 0xF5, 0x5C, 0x1A, 0x63, 0x12, 0x58, 0xD6, 0x9C, 0xF7, 0xA2, 0xDE, 0xF9,
            0xDE, 0x14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x90,
        ];
        // reason: the scalar is the 32 bytes behind the point.
        for (slot, byte) in signature.bytes.iter_mut().skip(32).zip(order_plus_marker) {
            *slot = byte;
        }
        assert_eq!(verify_with(&signature, &public), Status::CryptoMalformed);
        let no_point = Sr25519PublicKey { bytes: [0xFF; 32] };
        assert_eq!(verify_with(&signature, &no_point), Status::CryptoMalformed);
    }

    #[test]
    fn a_malformed_keypair_is_rejected_before_publication() {
        let mut malformed = keypair(1);
        malformed.bytes[64] ^= 1;
        let (status, public) = public_of(&malformed);
        assert_eq!((status, public.bytes), (Status::CryptoMalformed, [MARKER; 32]));
        let mut signature = Sr25519Signature { bytes: [MARKER; 64] };
        let status_2 = sign_with(&malformed, Some(NonNull::from(&signing())), &mut signature);
        assert_eq!((status_2, signature.bytes), (Status::CryptoMalformed, [MARKER; 64]));
        let mut child = Sr25519Keypair { bytes: [MARKER; 96] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status_3 = unsafe {
            bittensor_metal_crypto_sr25519_path_derive(
                Some(NonNull::from(&malformed)),
                lent(b"//Alice"),
                Some(NonNull::from(&mut child)),
            )
        };
        assert_eq!((status_3, child.bytes), (Status::CryptoMalformed, [MARKER; 96]));
    }

    #[test]
    fn signing_admits_its_input_before_writes() {
        let signer = keypair(1);
        let mut signature = Sr25519Signature { bytes: [MARKER; 64] };
        assert_eq!(sign_with(&signer, None, &mut signature), Status::InvalidArgument);
        let mut inputs = [signing(); 2];
        let misaligned =
            NonNull::from(&mut inputs).cast::<u8>().map_addr(|addr| addr.saturating_add(1));
        assert_eq!(
            sign_with(&signer, Some(misaligned.cast()), &mut signature),
            Status::MisalignedBuffer
        );
        let missing = Sr25519SignInput {
            context: Slice { ptr: ptr::null(), len: 1 },
            message: lent(BITTENSOR),
        };
        assert_eq!(
            sign_with(&signer, Some(NonNull::from(&missing)), &mut signature),
            Status::InvalidArgument
        );
        assert_eq!(signature.bytes, [MARKER; 64]);

        let mut storage = [signing(); 2];
        let before = storage.map(|carried| (carried.context.ptr, carried.message.ptr));
        let input = NonNull::from(&mut storage).cast::<Sr25519SignInput>();
        let entropy = Sr25519SigningEntropy { bytes: [2; 32] };
        // SAFETY: the signature lies over the sign input; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_sign(
                Some(NonNull::from(&signer)),
                Some(input),
                Some(NonNull::from(&entropy)),
                Some(input.cast()),
            )
        };
        assert_eq!(status, Status::OverlappingRanges);
        assert_eq!(storage.map(|carried| (carried.context.ptr, carried.message.ptr)), before);
    }

    #[test]
    fn every_export_rejects_overlap_before_writes() {
        let mut storage = [MARKER; 256];
        let base = NonNull::from(&mut storage).cast::<u8>();
        let bytes = Slice { ptr: base.as_ptr().cast_const(), len: 32 };
        let signing = Sr25519SignInput { context: bytes, message: bytes };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_1 = unsafe {
            bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
                Some(base.cast()),
                Some(base.cast()),
            )
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_2 =
            unsafe { bittensor_metal_crypto_sr25519_keypair_from_uri(bytes, Some(base.cast())) };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_3 = unsafe {
            bittensor_metal_crypto_sr25519_public_key(Some(base.cast()), Some(base.cast()))
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_4 =
            unsafe { bittensor_metal_crypto_junction_chain_code_derive(bytes, Some(base.cast())) };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_5 = unsafe {
            bittensor_metal_crypto_sr25519_path_derive(Some(base.cast()), bytes, Some(base.cast()))
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_6 = unsafe {
            bittensor_metal_crypto_sr25519_hard_derive(
                Some(base.cast()),
                Some(base.cast()),
                Some(base.cast()),
            )
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_7 = unsafe {
            bittensor_metal_crypto_sr25519_soft_derive(
                Some(base.cast()),
                Some(base.cast()),
                Some(base.cast()),
            )
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_8 = unsafe {
            bittensor_metal_crypto_sr25519_sign(
                Some(base.cast()),
                Some(NonNull::from(&signing)),
                Some(base.cast()),
                Some(base.cast()),
            )
        };
        let statuses =
            [status_1, status_2, status_3, status_4, status_5, status_6, status_7, status_8];
        assert_eq!(statuses, [Status::OverlappingRanges; 8]);
        assert_eq!(storage, [MARKER; 256]);
    }

    #[test]
    fn keypair_from_mini_secret_rejects_overlap_and_keeps_the_output() {
        let mut storage = [1_u8; 96];
        let output = NonNull::from(&mut storage).cast::<Sr25519Keypair>();
        // SAFETY: the mini-secret is the front of the output; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
                Some(output.cast()),
                Some(output),
            )
        };
        assert_eq!((status, storage), (Status::OverlappingRanges, [1; 96]));
    }

    #[test]
    fn hard_derive_rejects_overlap_and_keeps_the_output() {
        let mut parent = keypair(1);
        let before = parent.bytes;
        let chain_code = ChainCode { bytes: [2; 32] };
        let output = NonNull::from(&mut parent);
        // SAFETY: the output is the parent; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_hard_derive(
                Some(output),
                Some(NonNull::from(&chain_code)),
                Some(output),
            )
        };
        assert_eq!((status, parent.bytes), (Status::OverlappingRanges, before));

        let other = keypair(1);
        let mut child = Sr25519Keypair { bytes: [MARKER; 96] };
        let out_2 = NonNull::from(&mut child);
        // SAFETY: the chain code is the front of the output; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_sr25519_hard_derive(
                Some(NonNull::from(&other)),
                Some(out_2.cast()),
                Some(out_2),
            )
        };
        assert_eq!((status_2, child.bytes), (Status::OverlappingRanges, [MARKER; 96]));
    }

    #[test]
    fn soft_derive_rejects_overlap_and_keeps_the_output() {
        let mut parent = keypair(1);
        let before = parent.bytes;
        let chain_code = ChainCode { bytes: [2; 32] };
        let output = NonNull::from(&mut parent);
        // SAFETY: the output is the parent; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_soft_derive(
                Some(output),
                Some(NonNull::from(&chain_code)),
                Some(output),
            )
        };
        assert_eq!((status, parent.bytes), (Status::OverlappingRanges, before));

        let other = keypair(1);
        let mut child = Sr25519Keypair { bytes: [MARKER; 96] };
        let out_2 = NonNull::from(&mut child);
        let in_child = out_2.cast::<u8>().map_addr(|addr| addr.saturating_add(64));
        // SAFETY: the chain code lies inside the output; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_sr25519_soft_derive(
                Some(NonNull::from(&other)),
                Some(in_child.cast()),
                Some(out_2),
            )
        };
        assert_eq!((status_2, child.bytes), (Status::OverlappingRanges, [MARKER; 96]));
    }

    /// The crate's keypair of the mini-secret of ones, the parent of the derivation tests.
    fn expected_parent() -> Keypair {
        let mut parent = Keypair::ZERO;
        parent.expand(&[1; 32]);
        parent
    }

    #[test]
    fn the_all_zero_identity_keypair_signs_and_derives_the_recorded_children() {
        let identity = Sr25519Keypair { bytes: [0; 96] };
        let (status, public) = public_of(&identity);
        assert_eq!((status, public.bytes), (Status::Ok, [0; 32]));
        let mut signature = Sr25519Signature { bytes: [MARKER; 64] };
        assert_eq!(
            sign_with(&identity, Some(NonNull::from(&signing())), &mut signature),
            Status::Ok
        );
        assert_eq!(verify_with(&signature, &public), Status::Ok);
        let chain_code = ChainCode { bytes: [0; 32] };
        let hard_public = [
            0x2C, 0x5F, 0x0B, 0x2F, 0x26, 0xD1, 0xE1, 0x4C, 0xDD, 0x19, 0x37, 0x3C, 0xCB, 0x30,
            0xD1, 0x94, 0x7B, 0xC3, 0x76, 0x50, 0xDA, 0x80, 0x46, 0xE3, 0xD4, 0x83, 0xA3, 0xCF,
            0x89, 0x97, 0xAE, 0x4B,
        ];
        let soft_public = [
            0x26, 0x89, 0xE7, 0x69, 0xD7, 0xF5, 0x2A, 0xF3, 0x5C, 0xAE, 0x94, 0x60, 0xB0, 0x48,
            0x6A, 0xF6, 0x30, 0xB0, 0x4C, 0x8F, 0xB7, 0x0B, 0x54, 0xD5, 0x87, 0xAA, 0x32, 0x82,
            0x92, 0xC2, 0x65, 0x0E,
        ];
        let mut child = Sr25519Keypair { bytes: [MARKER; 96] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let hard = unsafe {
            bittensor_metal_crypto_sr25519_hard_derive(
                Some(NonNull::from(&identity)),
                Some(NonNull::from(&chain_code)),
                Some(NonNull::from(&mut child)),
            )
        };
        assert_eq!((hard, &child.bytes[64..]), (Status::Ok, &hard_public[..]));
        // SAFETY: as above.
        let soft = unsafe {
            bittensor_metal_crypto_sr25519_soft_derive(
                Some(NonNull::from(&identity)),
                Some(NonNull::from(&chain_code)),
                Some(NonNull::from(&mut child)),
            )
        };
        assert_eq!((soft, &child.bytes[64..]), (Status::Ok, &soft_public[..]));
        // SAFETY: as above; the empty path reads no byte.
        let path = unsafe {
            bittensor_metal_crypto_sr25519_path_derive(
                Some(NonNull::from(&identity)),
                lent(b""),
                Some(NonNull::from(&mut child)),
            )
        };
        assert_eq!((path, child.bytes), (Status::Ok, identity.bytes));
    }

    #[test]
    fn hard_derivation_matches_the_crate() {
        let parent = keypair(1);
        let chain_code = ChainCode { bytes: [2; 32] };
        let mut child = Sr25519Keypair { bytes: [MARKER; 96] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_hard_derive(
                Some(NonNull::from(&parent)),
                Some(NonNull::from(&chain_code)),
                Some(NonNull::from(&mut child)),
            )
        };
        let reference_parent = expected_parent();
        let mut expected = Keypair::ZERO;
        reference_parent.derive_hard(&[2; 32], &mut expected);
        drop(reference_parent);
        assert_eq!(status, Status::Ok);
        assert_eq!(&child.bytes[..], expected.expose_secret().as_flattened());
    }

    #[test]
    fn soft_derivation_matches_the_crate_and_writes_only_the_keypair() {
        let parent = keypair(1);
        let chain_code = ChainCode { bytes: [2; 32] };
        let mut children = [MARKER; 128];
        let output = NonNull::from(&mut children).cast::<Sr25519Keypair>();
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_soft_derive(
                Some(NonNull::from(&parent)),
                Some(NonNull::from(&chain_code)),
                Some(output),
            )
        };
        let reference_parent = expected_parent();
        let mut expected = Keypair::ZERO;
        let mut next_chain_code = [0_u8; 32];
        reference_parent.derive_soft(&[2; 32], &mut expected, &mut next_chain_code).unwrap();
        drop(reference_parent);
        assert_eq!(status, Status::Ok);
        assert_eq!(&children[..96], expected.expose_secret().as_flattened());
        assert_eq!(&children[96..], &[MARKER; 32]);
    }

    #[test]
    fn path_derivation_matches_the_crate_and_keeps_the_output_on_failure() {
        let parent = keypair(1);
        let mut by_path = Sr25519Keypair { bytes: [MARKER; 96] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let derived = unsafe {
            bittensor_metal_crypto_sr25519_path_derive(
                Some(NonNull::from(&parent)),
                lent(b"//Alice/0"),
                Some(NonNull::from(&mut by_path)),
            )
        };
        let reference_parent = expected_parent();
        let mut expected = Keypair::ZERO;
        suri::derive_path(&reference_parent, b"//Alice/0", &mut expected).unwrap();
        drop(reference_parent);
        assert_eq!(derived, Status::Ok);
        assert_eq!(&by_path.bytes[..], expected.expose_secret().as_flattened());
        // SAFETY: as above.
        let rejected = unsafe {
            bittensor_metal_crypto_sr25519_path_derive(
                Some(NonNull::from(&parent)),
                lent(b"//Alice//"),
                Some(NonNull::from(&mut by_path)),
            )
        };
        assert_eq!(rejected, Status::InvalidArgument);
        assert_eq!(&by_path.bytes[..], expected.expose_secret().as_flattened());
    }

    #[test]
    fn junction_chain_codes_match_the_crate() {
        let mut chain_code = ChainCode { bytes: [MARKER; 32] };
        // SAFETY: the junction is readable and the output valid for a write; they are distinct.
        let status = unsafe {
            bittensor_metal_crypto_junction_chain_code_derive(
                lent(b"Alice"),
                Some(NonNull::from(&mut chain_code)),
            )
        };
        assert_eq!(
            (status, chain_code.bytes),
            (Status::Ok, suri::junction_chain_code(b"Alice").unwrap())
        );
        // SAFETY: a null output is rejected before any write.
        let status_2 =
            unsafe { bittensor_metal_crypto_junction_chain_code_derive(lent(b"Alice"), None) };
        assert_eq!(status_2, Status::InvalidArgument);
    }

    #[test]
    fn empty_uris_are_rejected_and_the_development_phrase_is_not() {
        let mut output = Sr25519Keypair { bytes: [MARKER; 96] };
        assert_eq!(
            from_uri(Slice { ptr: ptr::null(), len: 0 }, &mut output),
            Status::InvalidArgument
        );
        assert_eq!(output.bytes, [MARKER; 96]);
        assert_eq!(from_uri(lent(DEVELOPMENT), &mut output), Status::Ok);
        let mut expected = Keypair::ZERO;
        expected.expand(&tests::development_root());
        assert_eq!(&output.bytes[..], expected.expose_secret().as_flattened());
    }

    #[test]
    fn keypair_from_uri_failures_keep_the_output() {
        let mut output = Sr25519Keypair { bytes: [MARKER; 96] };
        for uri in [
            &b"0x0000000000000000000000000000000000000000000000000000000000000000 "[..],
            b"0x0000000000000000000000000000000000000000000000000000000000000000//",
            b"abandon abandon",
            b"0x00",
            b"0x0000000000000000000000000000000000000000000000000000000000000000//Alice/",
        ] {
            assert_eq!(from_uri(lent(uri), &mut output), Status::InvalidArgument);
            assert_eq!(output.bytes, [MARKER; 96]);
        }
    }

    #[test]
    fn keypair_from_uri_rejects_overlap_and_keeps_the_output() {
        let mut storage = [b'0'; 128];
        storage[1] = b'x';
        let before = storage;
        let output = NonNull::from(&mut storage).cast::<Sr25519Keypair>();
        let uri = Slice { ptr: output.as_ptr().cast_const().cast(), len: 66 };
        // SAFETY: the output lies over the URI; the overlap is rejected before writes.
        let status = unsafe { bittensor_metal_crypto_sr25519_keypair_from_uri(uri, Some(output)) };
        assert_eq!((status, storage), (Status::OverlappingRanges, before));
    }

    #[test]
    fn path_derive_rejects_overlap_and_keeps_the_output() {
        let mut parent = keypair(1);
        let before = parent.bytes;
        let output = NonNull::from(&mut parent);
        // SAFETY: the output is the parent; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_sr25519_path_derive(Some(output), lent(b"//Alice"), Some(output))
        };
        assert_eq!((status, parent.bytes), (Status::OverlappingRanges, before));
    }
}
