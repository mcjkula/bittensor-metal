//! The call `SubtensorModule::register_limit`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::register_limit` in its pallet.
pub const CALL_INDEX: u8 = 134;

/// The layout of the arguments of the call `SubtensorModule::register_limit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `limit_price`, of type `u64`.
    pub limit_price: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 48,
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterLimitArguments` is 48 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterLimitArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 44;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.netuid.encode_into(rest)?;
        rest = self.hotkey.encode_into(rest)?;
        let (limit_price_wire, after_limit_price) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *limit_price_wire = self.limit_price.to_wire();
        rest = after_limit_price;
        Ok(rest)
    }
}
