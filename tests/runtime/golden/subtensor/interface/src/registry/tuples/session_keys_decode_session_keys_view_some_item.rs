//! The type `SessionKeys.decode_session_keys`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::key_type_id::KeyTypeId;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `SessionKeys.decode_session_keys`.
#[derive(Debug, Clone, Copy)]
pub struct SessionKeysDecodeSessionKeysViewSomeItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: Cursor<'input>,
    /// The `field_1` field of this event.
    pub field_1: KeyTypeId,
}

impl<'input> SessionKeysDecodeSessionKeysViewSomeItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = Cursor::read_event(rest)?;
        let (field_1, rest) = KeyTypeId::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
