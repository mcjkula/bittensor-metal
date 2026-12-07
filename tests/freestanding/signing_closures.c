#include <bittensor_metal.h>
#include <stddef.h>

typedef void (*Function)(void);

static Function const roots[] = {
#if defined(MEASURE_UNION) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_entropy_from_mnemonic,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_mini_secret_from_mnemonic,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_mnemonic_from_entropy,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_sr25519_keypair_from_mini_secret,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_sr25519_public_key,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD) || defined(MEASURE_ORDER) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_sr25519_sign,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_sr25519_verify,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD) || defined(MEASURE_ORDER) || defined(MEASURE_KEYS)
    (Function)bittensor_metal_crypto_ss58_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_base58_prefix,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_digest,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_extension_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_extension_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_extrinsic_metadata,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_spec_name,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_spec_version,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_value_cursor_call_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_value_cursor_extension_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_workspace_align,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_base58_prefix,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_type_path_cursor_type_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_workspace_align,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_type_path_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_value_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_value_cursor_skip,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_inner_account,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_inner_signing_message_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_next_key,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_next_key_expires_at,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_account,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_block_hash,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_call,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_death_exclusive,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_encoded_header,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_extension,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_extension_count,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_extension_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_extrinsics_root,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_implicit_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_number,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_parent_hash,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_period,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_state_root,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_outer_type_path_cursor_type_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_sr25519_encrypt,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_type_path_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_value_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_value_cursor_skip,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_transaction_workspace_align,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_relation_view,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_type_path_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_value_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_call_preimage_value_cursor_skip,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_subtensor_signing_transaction_account,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_PREIMAGE)
    (Function)bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_subtensor_signing_transaction_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_subtensor_signing_transaction_mortality_view,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_subtensor_signing_transaction_signing_message_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_subtensor_signing_transaction_workspace_align,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_signing_message_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_value_cursor_next,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_value_cursor_skip,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_call,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_decimals,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDINARY) || defined(MEASURE_PREIMAGE) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_metadata_proof_transaction_token_symbol,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_digest,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_spec_name,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_spec_version,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_decimals,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_token_symbol,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_root_per_id,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_encoded,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_metadata_proof_value_root_path_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_signing_payload_encode,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_ORDER)
    (Function)bittensor_metal_subtensor_versioned_order_signing_form,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init,
#endif
#if defined(MEASURE_UNION) || defined(MEASURE_SHIELD)
    (Function)bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init,
#endif
};

void footprint(void) {
    for (size_t i = 0; i < sizeof(roots) / sizeof(roots[0]); ++i) {
        Function volatile function = roots[i];
        (void)function;
    }
}
