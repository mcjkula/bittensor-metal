//! The type `pallet_subtensor.rpc_info.metagraph.SelectiveMetagraph.group_1`.

use runtime_interface::registry::pallet_subtensor::rpc_info::metagraph::selective_metagraph::group_1::Group1;

use crate::registry::substrate_fixed::fixed_i128::OptionalFixedI128;
use crate::registry::variants::{
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_subnet_volume,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in,
    pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo,
};

/// The fixed C fields of the `Group1Record` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Group1Record {
    /// The `alpha_in` field of this event.
    pub alpha_in:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord,
    /// The `alpha_out` field of this event.
    pub alpha_out:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord,
    /// The `tao_in` field of this event.
    pub tao_in: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord,
    /// The `alpha_out_emission` field of this event.
    pub alpha_out_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord,
    /// The `alpha_in_emission` field of this event.
    pub alpha_in_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord,
    /// The `tao_in_emission` field of this event.
    pub tao_in_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord,
    /// The `pending_alpha_emission` field of this event.
    pub pending_alpha_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord,
    /// The `pending_root_emission` field of this event.
    pub pending_root_emission:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord,
    /// The `subnet_volume` field of this event.
    pub subnet_volume:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_subnet_volume::OptionKindRecord,
    /// The `moving_price` field of this event.
    pub moving_price: OptionalFixedI128,
    /// The `rho` field of this event.
    pub rho: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `kappa` field of this event.
    pub kappa: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `min_allowed_weights` field of this event.
    pub min_allowed_weights:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The `max_weights_limit` field of this event.
    pub max_weights_limit:
        pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 6],
}

const _: () = assert!(
    size_of::<Group1Record>() == 184 && align_of::<Group1Record>() == 8,
    "the initialized payload"
);

impl From<Group1> for Group1Record {
    fn from(decoded: Group1) -> Self {
        let Group1 {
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
        } = decoded;
        Self { alpha_in: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord::from(alpha_in), alpha_out: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord::from(alpha_out), tao_in: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord::from(tao_in), alpha_out_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord::from(alpha_out_emission), alpha_in_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord::from(alpha_in_emission), tao_in_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord::from(tao_in_emission), pending_alpha_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_alpha_in::OptionKindRecord::from(pending_alpha_emission), pending_root_emission: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tao_in::OptionKindRecord::from(pending_root_emission), subnet_volume: pallet_subtensor_rpc_info_metagraph_selective_metagraph_subnet_volume::OptionKindRecord::from(subnet_volume), moving_price: OptionalFixedI128::from(moving_price), rho: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(rho), kappa: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(kappa), min_allowed_weights: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(min_allowed_weights), max_weights_limit: pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKindRecord::from(max_weights_limit), padding: [0; 6], }
    }
}
