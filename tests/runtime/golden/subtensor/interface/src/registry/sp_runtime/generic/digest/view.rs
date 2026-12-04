//! The type `sp_runtime.generic.digest.Digest`.

use crate::fixed::DecodeError;
use crate::sequence::sp_runtime_generic_digest_digest_logs::Cursor;

/// The decoded fields of `sp_runtime.generic.digest.Digest`.
#[derive(Debug, Clone, Copy)]
pub struct DigestView<'input> {
    /// The `logs` field of this event.
    pub logs: Cursor<'input>,
}

impl<'input> DigestView<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (logs, rest) = Cursor::read_event(rest)?;
        Ok((Self { logs }, rest))
    }
}
