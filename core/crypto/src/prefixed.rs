//! The SCALE length prefix that Substrate hashes in front of a sequence.

use scale::compact;

use crate::hash::blake2b::Blake2b;

/// Absorbs into `hash` the compact SCALE encoding of the sequence length `len`; `None`, with
/// nothing absorbed, when the length has no encoding.
pub(crate) fn absorb_length<const BYTES: usize>(
    len: usize,
    hash: &mut Blake2b<BYTES>,
) -> Option<()> {
    let mut prefix = [0_u8; compact::MAX_ENCODED_BYTES];
    let written = compact::encode_into(u128::try_from(len).ok()?, &mut prefix).ok()?;
    let (bytes, _) = prefix.split_at_checked(written)?;
    hash.update(bytes);
    Some(())
}
