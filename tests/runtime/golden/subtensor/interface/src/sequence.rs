//! Borrowed cursors and readers of encoded sequences.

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
pub mod compact;
pub mod delegate_info_runtime_api_get_delegated;
pub mod delegate_info_runtime_api_get_delegates;
pub mod ethereum_block_block_ommers;
pub mod ethereum_block_block_transactions;
pub mod ethereum_current_receipts;
pub mod ethereum_current_transaction_statuses;
pub mod ethereum_transaction_eip2930_eip2930_transaction_access_list;
pub mod ethereum_transaction_eip7702_eip7702_transaction_authorization_list;
pub mod evm_whitelisted_creators;
pub mod fp_rpc_transaction_status_logs;
pub mod gamma_runtime_api_get_gamma_balances;
pub mod gamma_runtime_api_get_gamma_deposits_for_coldkey;
pub mod genesis_builder_preset_names;
pub mod metadata_metadata_versions;
pub mod neuron_info_runtime_api_get_neurons;
pub mod neuron_info_runtime_api_get_neurons_lite;
pub mod output;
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
pub mod system_extrinsic_data;

use scale::compact::CompactError;

/// Reasons an encoded sequence cannot open a cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError<E> {
    /// An item is invalid or truncated.
    Item(E),
    /// The compact count is invalid or truncated.
    Length(CompactError),
    /// Bytes follow the last item.
    UnexpectedTrailingBytes,
}

/// The unread, already validated encoding of a sequence.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sequence<'input> {
    /// The unread item encodings.
    remaining: &'input [u8],
    /// The number of unread items.
    count: usize,
}

impl<'input> Sequence<'input> {
    /// Opens the whole of `input` if it is a sequence of values read by `read`.
    pub(crate) fn decode<T, E, F: Fn(&'input [u8]) -> Result<(T, &'input [u8]), E>>(
        input: &'input [u8],
        fixed_length: Option<usize>,
        read: F,
    ) -> Result<Self, DecodeError<E>> {
        let (items, rest) = Self::read(input, fixed_length, read)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(items)
    }

    /// Borrows one sequence at the front of `input`, returning its suffix.
    pub(crate) fn read<T, E, F: Fn(&'input [u8]) -> Result<(T, &'input [u8]), E>>(
        input: &'input [u8],
        fixed_length: Option<usize>,
        read: F,
    ) -> Result<(Self, &'input [u8]), DecodeError<E>> {
        let (count, remaining) = match fixed_length {
            Some(length) => (length, input),
            None => scale::sequence::decode_length(input).map_err(DecodeError::Length)?,
        };
        let rest = skip_items(remaining, count, |bytes| {
            let (_, after) = read(bytes).map_err(DecodeError::Item)?;
            Ok(after)
        })?;
        let consumed = remaining.len().saturating_sub(rest.len());
        let Some((remaining, _)) = remaining.split_at_checked(consumed) else {
            return Err(DecodeError::UnexpectedTrailingBytes);
        };
        Ok((Self { remaining, count }, rest))
    }

    /// Advances over one item, if any remains.
    pub(crate) fn next_item<T, E, F: FnOnce(&'input [u8]) -> Result<(T, &'input [u8]), E>>(
        &mut self,
        read: F,
    ) -> Result<Option<T>, E> {
        let Some(count) = self.count.checked_sub(1) else { return Ok(None) };
        let (item, remaining) = read(self.remaining)?;
        self.count = count;
        self.remaining = remaining;
        Ok(Some(item))
    }
}

/// Reads exactly `count` items and returns their suffix.
pub(crate) fn skip_items<'input, E, F: Fn(&'input [u8]) -> Result<&'input [u8], E>>(
    input: &'input [u8],
    count: usize,
    read: F,
) -> Result<&'input [u8], E> {
    let mut rest = input;
    for _ in 0..count {
        rest = read(rest)?;
    }
    Ok(rest)
}
