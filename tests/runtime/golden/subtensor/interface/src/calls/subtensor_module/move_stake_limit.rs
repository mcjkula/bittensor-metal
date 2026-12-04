//! The call `SubtensorModule::move_stake_limit`.

use scale::output::EncodeError;
use scale::primitive::{self, Primitive as _};

use crate::check::CheckedEncodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::move_stake_limit` in its pallet.
pub const CALL_INDEX: u8 = 149;

/// The layout of the arguments of the call `SubtensorModule::move_stake_limit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `origin_hotkey`, of type `sp_core::crypto::AccountId32`.
    pub origin_hotkey: AccountId32,
    /// The field `destination_hotkey`, of type `sp_core::crypto::AccountId32`.
    pub destination_hotkey: AccountId32,
    /// The field `origin_netuid`, of type `subtensor_runtime_common::NetUid`.
    pub origin_netuid: NetUid,
    /// The field `destination_netuid`, of type `subtensor_runtime_common::NetUid`.
    pub destination_netuid: NetUid,
    /// The field `alpha_amount`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha_amount: AlphaBalance,
    /// The field `limit_price`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub limit_price: TaoBalance,
    /// The field `allow_partial`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub allow_partial: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 96,
    "`BittensorMetalNodeSubtensorSubtensorModuleMoveStakeLimitArguments` is 96 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleMoveStakeLimitArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 87;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], CheckedEncodeError> {
        let _ = self.check()?;
        if output.len() < Self::ENCODED_BYTES {
            return Err(CheckedEncodeError::Output(EncodeError::OutputTooSmall));
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.origin_hotkey.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        rest = self.destination_hotkey.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        rest = self.origin_netuid.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        rest = self.destination_netuid.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        rest = self.alpha_amount.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        rest = self.limit_price.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        let (allow_partial_wire, after_allow_partial) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *allow_partial_wire = self.allow_partial.to_wire();
        rest = after_allow_partial;
        Ok(rest)
    }

    /// Validates every `bool` and `char` field of this layout.
    pub(crate) fn check(&self) -> Result<&Self, CheckedEncodeError> {
        if primitive::bool_from_byte(self.allow_partial).is_none() {
            return Err(CheckedEncodeError::Bool);
        }
        Ok(self)
    }
}
