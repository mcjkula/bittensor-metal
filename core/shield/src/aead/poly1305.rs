//! Poly1305 of RFC 8439 in whole blocks of 16 bytes: 3x44-bit limbs on 64-bit targets and
//! fused 5x26-bit limbs on 32-bit targets.

#[cfg(not(target_pointer_width = "64"))]
mod narrow;
#[cfg(target_pointer_width = "64")]
mod wide;

#[cfg(not(target_pointer_width = "64"))]
pub(crate) use narrow::Poly1305;
#[cfg(target_pointer_width = "64")]
pub(crate) use wide::Poly1305;

/// Bytes of a one-time key: r, then the pad s.
pub(crate) const KEY_BYTES: usize = 32;

/// Bytes of a block and of a tag.
pub(crate) const BLOCK_BYTES: usize = 16;

#[cfg(test)]
mod tests {
    use super::*;

    /// The tag of `message`, whose length is a multiple of 16, under `key`.
    fn tag(key: &[u8; KEY_BYTES], message: &[u8]) -> [u8; BLOCK_BYTES] {
        let (blocks, rest) = message.as_chunks::<BLOCK_BYTES>();
        assert_eq!(rest, []);
        let mut mac = Poly1305::EMPTY;
        mac.initialize(key);
        mac.absorb_blocks(blocks);
        let mut tag = [0; BLOCK_BYTES];
        mac.finalize(&mut tag);
        tag
    }

    /// `head` followed by zeros, then `tail`.
    fn bytes<const BYTES: usize>(head: &[u8], tail: &[u8]) -> [u8; BYTES] {
        let mut bytes = [0; BYTES];
        // reason: the head is shorter than `BYTES` and bounds the copy.
        for (slot, value) in bytes.iter_mut().zip(head) {
            *slot = *value;
        }
        // reason: the tail is shorter than `BYTES` and bounds the copy.
        for (slot, value) in bytes.iter_mut().rev().zip(tail.iter().rev()) {
            *slot = *value;
        }
        bytes
    }

    #[test]
    fn poly1305_matches_rfc_8439_a_3_vector_5() {
        let key = bytes::<KEY_BYTES>(&[2], &[]);
        assert_eq!(tag(&key, &[0xFF; 16]), bytes::<16>(&[3], &[]));
    }

    #[test]
    fn poly1305_matches_rfc_8439_a_3_vector_6() {
        let key = bytes::<KEY_BYTES>(&[2], &[0xFF; 16]);
        assert_eq!(tag(&key, &bytes::<16>(&[2], &[])), bytes::<16>(&[3], &[]));
    }

    #[test]
    fn poly1305_matches_rfc_8439_a_3_vector_7() {
        let key = bytes::<KEY_BYTES>(&[1], &[]);
        let mut message = [0xFF_u8; 48];
        message[16] = 0xF0;
        message[32] = 0x11;
        message[33..].fill(0);
        assert_eq!(tag(&key, &message), bytes::<16>(&[5], &[]));
    }

    #[test]
    fn poly1305_matches_rfc_8439_a_3_vector_8() {
        let key = bytes::<KEY_BYTES>(&[1], &[]);
        let mut message = [0xFF_u8; 48];
        message[16] = 0xFB;
        message[17..32].fill(0xFE);
        message[32..].fill(0x01);
        assert_eq!(tag(&key, &message), [0; 16]);
    }

    #[test]
    fn poly1305_matches_rfc_8439_a_3_vector_9() {
        let key = bytes::<KEY_BYTES>(&[2], &[]);
        let message = bytes::<16>(&[0xFD], &[0xFF; 15]);
        assert_eq!(tag(&key, &message), bytes::<16>(&[0xFA], &[0xFF; 15]));
    }
}
