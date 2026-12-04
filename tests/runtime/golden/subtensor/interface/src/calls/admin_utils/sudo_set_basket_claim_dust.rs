//! The call `AdminUtils::sudo_set_basket_claim_dust`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_basket_claim_dust` in its pallet.
pub const CALL_INDEX: u8 = 110;

/// The layout of the arguments of the call `AdminUtils::sudo_set_basket_claim_dust`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `row_cap_rao`, of type `u64`.
    pub row_cap_rao: u64,
    /// The field `row_bps`, of type `u16`.
    pub row_bps: u16,
    /// The field `slice_rao`, of type `u64`.
    pub slice_rao: u64,
    /// The field `forfeit_cap_rao`, of type `u64`.
    pub forfeit_cap_rao: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 32,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketClaimDustArguments` is 32 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketClaimDustArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 28;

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
        let (row_cap_rao_wire, after_row_cap_rao) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *row_cap_rao_wire = self.row_cap_rao.to_wire();
        rest = after_row_cap_rao;
        let (row_bps_wire, after_row_bps) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *row_bps_wire = self.row_bps.to_wire();
        rest = after_row_bps;
        let (slice_rao_wire, after_slice_rao) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *slice_rao_wire = self.slice_rao.to_wire();
        rest = after_slice_rao;
        let (forfeit_cap_rao_wire, after_forfeit_cap_rao) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *forfeit_cap_rao_wire = self.forfeit_cap_rao.to_wire();
        rest = after_forfeit_cap_rao;
        Ok(rest)
    }
}
