//! The three parts of an encoded recoverable signature.

use bittensor_crypto::secp256k1::{ecdsa, scalar};

/// Bytes of one secp256k1 scalar in big-endian form.
pub(crate) const SCALAR_BYTES: usize = scalar::ENCODED_BYTES;

const _: () = assert!(ecdsa::SIGNATURE_BYTES == 2 * SCALAR_BYTES + 1, "a signature is r, s and v");

/// The parts of `signature`: big-endian r, big-endian s, then the byte after s, a recovery id
/// or a recovery id plus an offset.
pub(crate) fn split(
    signature: &[u8; ecdsa::SIGNATURE_BYTES],
) -> (&[u8; SCALAR_BYTES], &[u8; SCALAR_BYTES], u8) {
    let [scalars @ .., v_byte] = signature;
    let r_bytes = scalars.first_chunk::<SCALAR_BYTES>().unwrap_or(&[0; SCALAR_BYTES]);
    let s_bytes = scalars.last_chunk::<SCALAR_BYTES>().unwrap_or(&[0; SCALAR_BYTES]);
    (r_bytes, s_bytes, *v_byte)
}
