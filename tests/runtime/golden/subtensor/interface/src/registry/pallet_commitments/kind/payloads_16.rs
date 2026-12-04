//! The decoded native payloads in this range of SCALE tags.

use crate::sequence::system_extrinsic_data::Cursor;

/// The fields of the upstream `Raw127` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw127 {
    /// The `value` field of this event.
    pub value: [u8; 127],
}

/// The fields of the upstream `Raw128` variant.
#[derive(Debug, Clone, Copy)]
pub struct Raw128 {
    /// The `value` field of this event.
    pub value: [u8; 128],
}

/// The fields of the upstream `BlakeTwo256` variant.
#[derive(Debug, Clone, Copy)]
pub struct BlakeTwo256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
}

/// The fields of the upstream `Sha256` variant.
#[derive(Debug, Clone, Copy)]
pub struct Sha256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
}

/// The fields of the upstream `Keccak256` variant.
#[derive(Debug, Clone, Copy)]
pub struct Keccak256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
}

/// The fields of the upstream `ShaThree256` variant.
#[derive(Debug, Clone, Copy)]
pub struct ShaThree256 {
    /// The `value` field of this event.
    pub value: [u8; 32],
}

/// The fields of the upstream `TimelockEncrypted` variant.
#[derive(Debug, Clone, Copy)]
pub struct TimelockEncrypted<'input> {
    /// The `encrypted` field of this event.
    pub encrypted: Cursor<'input>,
    /// The `reveal_round` field of this event.
    pub reveal_round: u64,
}
