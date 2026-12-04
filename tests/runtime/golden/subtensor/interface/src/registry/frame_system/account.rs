//! The type `frame_system::AccountInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_balances::account;

/// The layout of `frame_system::AccountInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Account {
    /// The field `nonce`, of type `u32`.
    pub nonce: u32,
    /// The field `consumers`, of type `u32`.
    pub consumers: u32,
    /// The field `providers`, of type `u32`.
    pub providers: u32,
    /// The field `sufficients`, of type `u32`.
    pub sufficients: u32,
    /// The field `data`, of type `pallet_balances::types::AccountData`.
    pub data: account::Account,
}

const _: () = assert!(
    size_of::<Account>() == 56,
    "`BittensorMetalNodeSubtensorFrameSystemAccount` is 56 bytes"
);
const _: () = assert!(
    align_of::<Account>() == 8,
    "`BittensorMetalNodeSubtensorFrameSystemAccount` is aligned to 8"
);

impl Account {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 56;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (nonce, rest) = fixed::scalar::<u32>(rest)?;
        let (consumers, rest) = fixed::scalar::<u32>(rest)?;
        let (providers, rest) = fixed::scalar::<u32>(rest)?;
        let (sufficients, rest) = fixed::scalar::<u32>(rest)?;
        let (data, rest) = account::Account::decode(rest)?;
        Ok((Self { nonce, consumers, providers, sufficients, data }, rest))
    }
}
