//! The call `AdminUtils::sudo_set_basket_min_trade_tao`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_basket_min_trade_tao` in its pallet.
pub const CALL_INDEX: u8 = 113;

/// The layout of the arguments of the call `AdminUtils::sudo_set_basket_min_trade_tao`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `min_trade_rao`, of type `u64`.
    pub min_trade_rao: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketMinTradeTaoArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketMinTradeTaoArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 10;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        let (min_trade_rao_wire, after_min_trade_rao) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *min_trade_rao_wire = self.min_trade_rao.to_wire();
        rest = after_min_trade_rao;
        Ok(rest)
    }
}
