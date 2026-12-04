//! The transaction extension `CheckSpecVersion`.

/// The encoded implicit value. The explicit value encodes to no bytes.
pub const IMPLICIT: &[u8] = &[0xF3, 0x01, 0x00, 0x00];
