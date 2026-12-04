//! The decoded native payloads in this range of SCALE tags.

use crate::sequence::system_extrinsic_data::Cursor;

/// The fields of the upstream `BigRaw` variant.
#[derive(Debug, Clone, Copy)]
pub struct BigRaw<'input> {
    /// The `value` field of this event.
    pub value: Cursor<'input>,
}

/// The fields of the upstream `TimelockRevealFailed` variant.
#[derive(Debug, Clone, Copy)]
pub struct TimelockRevealFailed<'input> {
    /// The `encrypted` field of this event.
    pub encrypted: Cursor<'input>,
    /// The `reveal_round` field of this event.
    pub reveal_round: u64,
}
