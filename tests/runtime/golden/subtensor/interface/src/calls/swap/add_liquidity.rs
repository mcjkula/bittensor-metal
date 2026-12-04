//! The call `Swap::add_liquidity`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::pallet_subtensor_swap::pallet::tick_index::TickIndex;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `Swap` in the runtime.
pub const PALLET_INDEX: u8 = 28;

/// The index of the call `Swap::add_liquidity` in its pallet.
pub const CALL_INDEX: u8 = 1;

/// The layout of the arguments of the call `Swap::add_liquidity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `tick_low`, of type `pallet_subtensor_swap::pallet::TickIndex`.
    pub tick_low: TickIndex,
    /// The field `tick_high`, of type `pallet_subtensor_swap::pallet::TickIndex`.
    pub tick_high: TickIndex,
    /// The field `liquidity`, of type `u64`.
    pub liquidity: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 56,
    "`BittensorMetalNodeSubtensorSwapAddLiquidityArguments` is 56 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSwapAddLiquidityArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 52;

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
        rest = self.hotkey.encode_into(rest)?;
        rest = self.netuid.encode_into(rest)?;
        rest = self.tick_low.encode_into(rest)?;
        rest = self.tick_high.encode_into(rest)?;
        let (liquidity_wire, after_liquidity) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *liquidity_wire = self.liquidity.to_wire();
        rest = after_liquidity;
        Ok(rest)
    }
}
