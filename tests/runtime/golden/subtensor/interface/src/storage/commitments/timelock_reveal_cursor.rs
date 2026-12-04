//! The storage entry `Commitments::TimelockRevealCursor`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the field `value` of the value of the storage entry
/// `Commitments.TimelockRevealCursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CommitmentsTimelockRevealCursorFields {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
}

const _: () = assert!(
    size_of::<CommitmentsTimelockRevealCursorFields>() == 34,
    "the C struct of the field `value` of the value of the storage entry `Commitments.TimelockRevealCursor` is 34 bytes"
);
const _: () = assert!(
    align_of::<CommitmentsTimelockRevealCursorFields>() == 2,
    "the C struct of the field `value` of the value of the storage entry `Commitments.TimelockRevealCursor` is aligned to 2"
);

impl CommitmentsTimelockRevealCursorFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = AccountId32::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `Commitments.TimelockRevealCursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CommitmentsTimelockRevealCursor {
    /// The field `value`, of type `(subtensor_runtime_common::NetUid,
    /// sp_core::crypto::AccountId32)`.
    pub value: CommitmentsTimelockRevealCursorFields,
}

const _: () = assert!(
    size_of::<CommitmentsTimelockRevealCursor>() == 34,
    "`BittensorMetalNodeSubtensorCommitmentsTimelockRevealCursor` is 34 bytes"
);
const _: () = assert!(
    align_of::<CommitmentsTimelockRevealCursor>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsTimelockRevealCursor` is aligned to 2"
);

impl CommitmentsTimelockRevealCursor {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = CommitmentsTimelockRevealCursorFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The key of the storage entry `Commitments::TimelockRevealCursor`.
pub const KEY: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0x60, 0x69, 0xF2, 0x34, 0x1B, 0x15, 0xF5, 0x58, 0x22, 0x20, 0x57, 0xF2, 0xA3, 0x7C, 0xEB, 0x88,
];

/// Writes the storage key of `Commitments::TimelockRevealCursor` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Commitments::TimelockRevealCursor`.
pub fn decode(input: &[u8]) -> Result<CommitmentsTimelockRevealCursor, DecodeError> {
    fixed::complete(input, CommitmentsTimelockRevealCursor::decode)
}
