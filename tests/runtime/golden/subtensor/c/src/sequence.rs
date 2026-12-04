//! The C cursors of decoded sequences.

pub mod aura_authorities;
pub mod balances_freezes;
pub mod balances_holds;
pub mod balances_locks;
pub mod balances_reserves;
pub mod beta_basket_runtime_api_get_all_validator_baskets;
pub mod beta_basket_runtime_api_get_beta_portfolio;
pub mod beta_basket_runtime_api_get_root_basket_claim_previews;
pub mod beta_basket_runtime_api_get_root_basket_portfolio;
pub mod beta_basket_runtime_api_get_root_basket_positions;
pub mod beta_basket_runtime_api_get_validator_basket;
pub mod block_builder_inherent_extrinsics;
pub mod commitments_channel_revealed_commitments;
pub mod commitments_timelocked_index;
pub mod contracts_api_call_events_view_some;
pub mod delegate_info_runtime_api_get_delegated;
pub mod delegate_info_runtime_api_get_delegates;
pub mod ethereum_block_block_ommers;
pub mod ethereum_block_block_transactions;
pub mod ethereum_current_receipts;
pub mod ethereum_current_transaction_statuses;
pub mod ethereum_transaction_eip2930_eip2930_transaction_access_list;
pub mod ethereum_transaction_eip7702_eip7702_transaction_authorization_list;
pub mod event_record;
pub mod evm_whitelisted_creators;
pub mod fp_rpc_transaction_status_logs;
pub mod gamma_runtime_api_get_gamma_balances;
pub mod gamma_runtime_api_get_gamma_deposits_for_coldkey;
pub mod genesis_builder_preset_names;
pub mod metadata_metadata_versions;
pub mod neuron_info_runtime_api_get_neurons;
pub mod neuron_info_runtime_api_get_neurons_lite;
pub mod pallet_commitments_types_commitment_fields;
pub mod pallet_contracts_storage_contract_delegate_dependencies_fields;
pub mod pallet_grandpa_pallet_event_view_new_authorities_authority_set;
pub mod pallet_limit_orders_authorization_account_order_approvals_orders_fields;
pub mod pallet_subtensor_pallet_event_view_batch_weights_completed_field0;
pub mod pallet_subtensor_pallet_event_view_incentive_alpha_emitted_to_miners_emissions;
pub mod pallet_subtensor_pallet_event_view_set_children_scheduled_field3;
pub mod pallet_subtensor_pallet_event_view_subnet_emission_weights_set_weights;
pub mod pallet_subtensor_pallet_event_view_subnet_gamma_emission_set_shares;
pub mod pallet_subtensor_pallet_event_view_weights_batch_revealed_field2;
pub mod pallet_subtensor_rpc_info_basket_info_basket_summary_holdings;
pub mod pallet_subtensor_rpc_info_basket_info_beta_pricing_page_pricing;
pub mod pallet_subtensor_rpc_info_delegate_info_delegate_nominators;
pub mod pallet_subtensor_rpc_info_delegate_info_delegate_nominators_item_field1;
pub mod pallet_subtensor_rpc_info_dynamic_info_dynamic_subnet_name;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_axons;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_dividends;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_emission;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_identities;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_last_update;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_pruning_score;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_tao_dividends_per_hotkey;
pub mod pallet_subtensor_rpc_info_metagraph_metagraph_tao_stake;
pub mod pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments_view_some;
pub mod pallet_subtensor_rpc_info_neuron_info_neuron_stake;
pub mod pallet_subtensor_rpc_info_neuron_info_neuron_weights;
pub mod pallet_subtensor_rpc_info_show_subnet_subnet_emission_history;
pub mod pallet_subtensor_rpc_info_subnet_info_subnet_network_connect;
pub mod proxy_announcements_field0;
pub mod proxy_filter_runtime_api_get_proxy_filters;
pub mod proxy_filter_runtime_api_get_proxy_types;
pub mod proxy_proxies_field0;
pub mod scheduler_agenda;
pub mod session_keys_decode_session_keys_view_some;
pub mod sp_consensus_babe_babe_configuration_authorities;
pub mod sp_inherents_inherent_fields;
pub mod sp_runtime_generic_digest_digest_logs;
pub mod sp_runtime_transaction_validity_valid_transaction_requires;
pub mod sp_version_runtime_version_apis;
pub mod stake_info_runtime_api_get_stake_availability_for_coldkeys;
pub mod stake_info_runtime_api_get_stake_availability_for_coldkeys_item_field1;
pub mod stake_info_runtime_api_get_stake_info_for_coldkey;
pub mod stake_info_runtime_api_get_stake_info_for_coldkeys;
pub mod subnet_info_runtime_api_get_all_dynamic_info;
pub mod subnet_info_runtime_api_get_all_metagraphs;
pub mod subnet_info_runtime_api_get_subnet_hyperparams_v3_view_some;
pub mod subnet_info_runtime_api_get_subnets_info;
pub mod subnet_info_runtime_api_get_subnets_info_v2;
pub mod subtensor_module_active;
pub mod subtensor_module_associated_uids_by_evm_address;
pub mod subtensor_module_consensus;
pub mod subtensor_module_crv3_weight_commits;
pub mod subtensor_module_deferred_basket_debts_fields;
pub mod subtensor_module_dissolve_cleanup_queue;
pub mod subtensor_module_loaded_emission;
pub mod subtensor_module_network_registration_queue;
pub mod subtensor_module_root_claimable;
pub mod subtensor_module_stake_weight;
pub mod subtensor_module_staking_hotkeys;
pub mod subtensor_module_timelocked_weight_commits;
pub mod subtensor_module_weight_commits;
pub mod subtensor_module_weights;
pub mod subtensor_runtime_common_proxy_filter_mode_view_allow;
pub mod swap_runtime_api_current_alpha_price_all;
pub mod system_event_topics;
pub mod system_events;
pub mod system_extrinsic_data;

use core::ptr::NonNull;

use c::range::{self, Extent};
use c::slice::{self, Slice};
use c::status::Status;

/// One decoded sequence's C cursor, tagged by its parent type index plus one.
///
/// The C header exposes the last four words as opaque storage. The pointer stays a pointer
/// when the cursor is copied.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Cursor<const TAG: usize> {
    /// Number of items in the sequence.
    length: usize,
    /// Remaining encoded bytes.
    remaining: Slice,
    /// Number of items already read.
    index: usize,
    /// The parent type's tag.
    tag: usize,
}

const _: () = assert!(
    size_of::<Cursor<0>>() == 5 * size_of::<usize>()
        && align_of::<Cursor<0>>() == align_of::<usize>()
        && core::mem::offset_of!(Cursor<0>, remaining) == size_of::<usize>()
        && core::mem::offset_of!(Cursor<0>, index) == 3 * size_of::<usize>()
        && core::mem::offset_of!(Cursor<0>, tag) == 4 * size_of::<usize>(),
    "the cursor is a length and four pointer-sized words"
);

impl<const TAG: usize> Cursor<TAG> {
    /// The initialized storage of an absent sequence, with no live cursor.
    pub(crate) const INACTIVE: Self =
        Self { length: 0, remaining: Slice { ptr: core::ptr::null(), len: 0 }, index: 0, tag: 0 };

    /// Opens the cursor at the start of the validated sequence.
    pub(crate) const fn start(length: usize, remaining: Slice) -> Self {
        Self { length, remaining, index: 0, tag: TAG }
    }

    /// Opens a cursor over the typed view's remaining items.
    pub(crate) const fn start_counted(remaining: &(usize, &[u8])) -> Self {
        let &(length, bytes) = remaining;
        Self::start(length, Slice { ptr: bytes.as_ptr(), len: bytes.len() })
    }

    /// Opens a cursor over the bytes of a validated sequence.
    pub(crate) const fn start_bytes(bytes: &[u8]) -> Self {
        Self::start(bytes.len(), Slice { ptr: bytes.as_ptr(), len: bytes.len() })
    }
}

/// Admits the cursor and its destinations, decodes one item, then commits the results.
///
/// # Safety
///
/// A non-null cursor is readable and writable. The remaining bytes are valid and stable.
/// Non-null destinations are writable.
pub(crate) unsafe fn advance<
    T,
    E,
    F: FnOnce(&[u8]) -> Result<(T, &[u8]), E>,
    P: FnOnce(Option<NonNull<T>>) -> Result<NonNull<T>, slice::PointerError>,
    const TAG: usize,
>(
    cursor: Option<NonNull<Cursor<TAG>>>,
    output_item: Option<NonNull<T>>,
    output_has_item: Option<NonNull<u8>>,
    fixed_length: Option<usize>,
    admit_item: P,
    decode: F,
) -> Result<(), Status> {
    let cursor = slice::aligned(cursor).map_err(|_failure| Status::InvalidArgument)?;
    // SAFETY: admission checked the extent, and the caller supplies an initialized cursor.
    let state = unsafe { cursor.read_unaligned() };
    if fixed_length.is_some_and(|length| state.length != length) {
        return Err(Status::InvalidArgument);
    }
    if state.tag != TAG || state.index > state.length {
        return Err(Status::InvalidArgument);
    }
    if state.index == state.length && state.remaining.len != 0 {
        return Err(Status::InvalidArgument);
    }
    let borrowed = state.remaining.extent();
    let _ = borrowed.range().map_err(Status::extent)?;
    let writable = [
        Extent::pointee(Some(cursor)),
        Extent::pointee(output_item),
        Extent::pointee(output_has_item),
    ];
    let _ = range::admit(writable, [borrowed]).map_err(Status::ranges)?;
    let has_item = slice::unaligned(output_has_item).map_err(|_failure| Status::InvalidArgument)?;
    let item = admit_item(output_item).map_err(|_failure| Status::InvalidArgument)?;
    // SAFETY: the ranges are disjoint, and the caller lends initialized, stable bytes.
    let input = unsafe { state.remaining.bytes() }.map_err(Status::extent)?;
    if state.index == state.length {
        // SAFETY: admission proved the destination separate, and the caller lends the slot.
        unsafe { has_item.write_unaligned(0) };
        return Ok(());
    }
    let (decoded, rest) = decode(input).map_err(|_failure| Status::RuntimeDecodeMalformed)?;
    let index = state.index.saturating_add(1);
    if index == state.length && !rest.is_empty() {
        return Err(Status::InvalidArgument);
    }
    let remaining = Slice { ptr: rest.as_ptr(), len: rest.len() };
    let advanced = Cursor { length: state.length, remaining, index, tag: state.tag };
    // SAFETY: the three destinations are admitted and disjoint from the input and one another.
    unsafe { item.write_unaligned(decoded) };
    // SAFETY: the three destinations are admitted and disjoint from the input and one another.
    unsafe { cursor.write_unaligned(advanced) };
    // SAFETY: the three destinations are admitted and disjoint from the input and one another.
    unsafe { has_item.write_unaligned(1) };
    Ok(())
}
