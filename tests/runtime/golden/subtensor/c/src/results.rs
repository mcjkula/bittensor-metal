//! The C layouts and status mapping of decoded records.

pub mod frame_system_last_runtime_upgrade_view;
pub mod frame_system_limits_block_weights;
pub mod frame_system_limits_block_weights_per_class;
pub mod frame_system_limits_weights_per_class;
pub mod frame_system_limits_weights_per_class_max_extrinsic;
pub mod frame_system_phase;
pub mod pallet_contracts_wasm_code;
pub mod pallet_grandpa_stored;
pub mod pallet_limit_orders_order_status;
pub mod pallet_subtensor_pallet_chain_identity_v2_view;
pub mod pallet_subtensor_pallet_gamma_deposit;
pub mod pallet_subtensor_pallet_neuron_certificate_view;
pub mod pallet_subtensor_pallet_pending_mech_weight_delegate_move;
pub mod pallet_subtensor_pallet_subnet_identity_v3_view;
pub mod pallet_subtensor_rpc_info_stake_info_stake;
pub mod pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams;
pub mod pallet_subtensor_rpc_info_subnet_info_subnet_hyperparams_v2;
pub mod pallet_subtensor_subnets_leasing_subnet_lease;
pub mod pallet_transaction_payment_types_fee_details;
pub mod pallet_transaction_payment_types_runtime_dispatch;
pub mod sp_version_runtime_version_view;
pub mod sp_weights_weight_v2_weight_fields;
pub mod stake_info_runtime_api_get_stake_info_for_hotkey_coldkey_netuid;
pub mod subnet_info_runtime_api_get_subnet_hyperparams;
pub mod subnet_info_runtime_api_get_subnet_hyperparams_v2;
pub mod system_block_weight;

use c::status::Status;
use runtime_interface::results::DecodeError;

/// Maps an invalid borrowed result to the frozen C status.
pub(crate) const fn status(failure: DecodeError) -> Status {
    match failure {
        DecodeError::UnexpectedTrailingBytes
        | DecodeError::Fixed(_)
        | DecodeError::Text(_)
        | DecodeError::Items(_)
        | DecodeError::Compact(_)
        | DecodeError::Bytes(_) => Status::RuntimeDecodeMalformed,
    }
}
