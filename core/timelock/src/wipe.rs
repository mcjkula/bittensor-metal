//! The wipes of secret words and bytes.

pub(crate) use bittensor_crypto::wipe::bytes;
use zeroize::Zeroize as _;

/// Wipes `words` with the dependency's wipe: one volatile store per word, which the optimizer
/// places at each caller, so the wiped limbs never have to be stored for an out-of-line call.
pub(crate) fn words<const N: usize>(words: &mut [u64; N]) {
    words.zeroize();
}
