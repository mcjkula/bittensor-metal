//! The transaction extension `CheckTxVersion`.

/// The encoded implicit value. The explicit value encodes to no bytes.
pub const IMPLICIT: &[u8] = &[0x02, 0x00, 0x00, 0x00];
