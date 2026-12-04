//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_1`.

use crate::fixed::DecodeError;
use crate::registry::substrate_fixed::fixed_i128::{self, FixedI128};
use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_subnet_volume,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The decoded fields of `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_1`.
#[derive(Debug, Clone, Copy)]
pub struct Group1 {
    /// The `alpha_in` field of this event.
    pub alpha_in: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKind,
    /// The `alpha_out` field of this event.
    pub alpha_out: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKind,
    /// The `tao_in` field of this event.
    pub tao_in: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKind,
    /// The `alpha_out_emission` field of this event.
    pub alpha_out_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKind,
    /// The `alpha_in_emission` field of this event.
    pub alpha_in_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKind,
    /// The `tao_in_emission` field of this event.
    pub tao_in_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKind,
    /// The `pending_alpha_emission` field of this event.
    pub pending_alpha_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKind,
    /// The `pending_root_emission` field of this event.
    pub pending_root_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKind,
    /// The `subnet_volume` field of this event.
    pub subnet_volume:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_subnet_volume::OptionKind,
    /// The `moving_price` field of this event.
    pub moving_price: Option<FixedI128>,
    /// The `rho` field of this event.
    pub rho: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `kappa` field of this event.
    pub kappa: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `min_allowed_weights` field of this event.
    pub min_allowed_weights:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
    /// The `max_weights_limit` field of this event.
    pub max_weights_limit:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind,
}

impl Group1 {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (alpha_in, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::read(rest)?;
        let (alpha_out, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::read(rest)?;
        let (tao_in, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::read(rest)?;
        let (alpha_out_emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::read(rest)?;
        let (alpha_in_emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::read(rest)?;
        let (tao_in_emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::read(rest)?;
        let (pending_alpha_emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::read(rest)?;
        let (pending_root_emission, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::read(rest)?;
        let (subnet_volume, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_subnet_volume::read(rest)?;
        let (moving_price, rest) = fixed_i128::read_optional(rest)?;
        let (rho, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (kappa, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (min_allowed_weights, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        let (max_weights_limit, rest) =
            pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::read(rest)?;
        Ok((
            Self {
                alpha_in,
                alpha_out,
                tao_in,
                alpha_out_emission,
                alpha_in_emission,
                tao_in_emission,
                pending_alpha_emission,
                pending_root_emission,
                subnet_volume,
                moving_price,
                rho,
                kappa,
                min_allowed_weights,
                max_weights_limit,
            },
            rest,
        ))
    }
}
