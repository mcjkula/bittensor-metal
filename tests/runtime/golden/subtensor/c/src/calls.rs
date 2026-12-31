//! Pallet call encoders.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_remark_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemRemarkArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).remark, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_set_heap_pages_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemSetHeapPagesArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[0, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).pages, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_set_code_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemSetCodeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).code, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_set_code_without_checks_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemSetCodeWithoutChecksArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).code, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_set_storage_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemSetStorageArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_146(&raw const (*ptr).items, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_kill_storage_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemKillStorageArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_148(&raw const (*ptr).keys, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_kill_prefix_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemKillPrefixArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).prefix, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).subkeys, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_remark_with_event_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemRemarkWithEventArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).remark, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_authorize_upgrade_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemAuthorizeUpgradeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[0, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).code_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_authorize_upgrade_without_checks_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSystemAuthorizeUpgradeWithoutChecksArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[0, 10])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).code_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_system_apply_authorized_upgrade_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemApplyAuthorizedUpgradeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[0, 11])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).code, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_timestamp_set_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTimestampSetArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[2, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_13(&raw const (*ptr).now, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_grandpa_report_equivocation_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorGrandpaReportEquivocationArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[4, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_165(
                &raw const (*ptr).equivocation_proof,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_178(&raw const (*ptr).key_owner_proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_grandpa_report_equivocation_unsigned_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorGrandpaReportEquivocationUnsignedArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[4, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_165(
                &raw const (*ptr).equivocation_proof,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_178(&raw const (*ptr).key_owner_proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_grandpa_note_stalled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorGrandpaNoteStalledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[4, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).delay, field_depth, sink)?;
            crate::encode::encode_type_4(
                &raw const (*ptr).best_finalized_block_number,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_transfer_allow_death_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesTransferAllowDeathArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_force_transfer_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesForceTransferArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_transfer_keep_alive_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesTransferKeepAliveArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_transfer_all_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesTransferAllArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).keep_alive, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_force_unreserve_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesForceUnreserveArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).who, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_upgrade_accounts_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesUpgradeAccountsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_183(&raw const (*ptr).who, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_force_set_balance_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesForceSetBalanceArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).who, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).new_free, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_force_adjust_total_issuance_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesForceAdjustTotalIssuanceArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_184(&raw const (*ptr).direction, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).delta, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_balances_burn_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesBurnArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[5, 10])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).keep_alive, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).dests, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).weights, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_mechanism_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetMechanismWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 119])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).dests, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).weights, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_batch_set_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBatchSetWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 80])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_53(&raw const (*ptr).netuids, field_depth, sink)?;
            crate::encode::encode_type_187(&raw const (*ptr).weights, field_depth, sink)?;
            crate::encode::encode_type_191(&raw const (*ptr).version_keys, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitWeightsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 96])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).commit_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_mechanism_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitMechanismWeightsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<37, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 115])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).commit_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_batch_commit_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBatchCommitWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 100])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_53(&raw const (*ptr).netuids, field_depth, sink)?;
            crate::encode::encode_type_52(&raw const (*ptr).commit_hashes, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_reveal_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRevealWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 97])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).uids, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).values, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).salt, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_reveal_mechanism_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRevealMechanismWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 116])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).uids, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).values, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).salt, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_crv3_mechanism_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitCrv3MechanismWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 117])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_192(&raw const (*ptr).commit, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).reveal_round, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_batch_reveal_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBatchRevealWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 98])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_193(&raw const (*ptr).uids_list, field_depth, sink)?;
            crate::encode::encode_type_193(&raw const (*ptr).values_list, field_depth, sink)?;
            crate::encode::encode_type_193(&raw const (*ptr).salts_list, field_depth, sink)?;
            crate::encode::encode_type_74(&raw const (*ptr).version_keys, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_decrease_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDecreaseTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 65])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_increase_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorIncreaseTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 66])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_add_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAddStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount_staked, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_remove_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRemoveStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).amount_unstaked, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_serve_axon_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorServeAxonArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<30, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).version, field_depth, sink)?;
            crate::encode::encode_type_9(&raw const (*ptr).ip, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).port, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).ip_type, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).protocol, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).placeholder1, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).placeholder2, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_serve_axon_tls_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorServeAxonTlsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 40])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).version, field_depth, sink)?;
            crate::encode::encode_type_9(&raw const (*ptr).ip, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).port, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).ip_type, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).protocol, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).placeholder1, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).placeholder2, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).certificate, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_serve_prometheus_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorServePrometheusArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<27, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).version, field_depth, sink)?;
            crate::encode::encode_type_9(&raw const (*ptr).ip, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).port, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).ip_type, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_register_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRegisterArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).block_number, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).nonce, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).work, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_root_register_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRootRegisterArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 62])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_burned_register_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBurnedRegisterArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pow_register_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPowRegisterArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<84, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 152])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).work_block, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).nonce, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).work, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapHotkeyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 70])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).new_hotkey, field_depth, sink)?;
            crate::encode::encode_type_194(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_hotkey_v2_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapHotkeyV2Args>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 72])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).new_hotkey, field_depth, sink)?;
            crate::encode::encode_type_194(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).keep_stake, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_coldkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapColdkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 200])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_childkey_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetChildkeyTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<38, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 75])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_set_tx_childkey_take_rate_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSetTxChildkeyTakeRateLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 69])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).tx_rate_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_set_min_childkey_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSetMinChildkeyTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 76])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_set_max_childkey_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSetMaxChildkeyTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 77])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_register_network_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRegisterNetworkArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 59])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_dissolve_network_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDissolveNetworkArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 61])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).coldkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_children_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetChildrenArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 67])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_50(&raw const (*ptr).children, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_schedule_swap_coldkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorScheduleSwapColdkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 73])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).new_coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_identity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetIdentityArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 68])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).name, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).url, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).github_repo, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).image, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).discord, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).description, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).additional, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_subnet_identity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetSubnetIdentityArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 78])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).subnet_name, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).github_repo, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).subnet_contact, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).subnet_url, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).discord, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).description, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).logo_url, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).additional, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_register_network_with_identity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRegisterNetworkWithIdentityArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 79])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_70(&raw const (*ptr).identity, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_unstake_all_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUnstakeAllArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 83])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_unstake_all_alpha_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUnstakeAllAlphaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 84])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_move_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMoveStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<78, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 85])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).origin_hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_transfer_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTransferStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<78, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 86])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_coldkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<46, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 87])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_add_stake_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAddStakeLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<53, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 88])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount_staked, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).limit_price, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).allow_partial, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_remove_stake_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRemoveStakeLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<53, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 89])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).amount_unstaked, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).limit_price, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).allow_partial, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_stake_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapStakeLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<55, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 90])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).limit_price, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).allow_partial, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_move_stake_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMoveStakeLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<87, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 149])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).origin_hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).limit_price, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).allow_partial, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_try_associate_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTryAssociateHotkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 91])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_start_call_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorStartCallArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 92])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_associate_evm_key_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAssociateEvmKeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<97, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 93])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_55(&raw const (*ptr).evm_key, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).block_number, field_depth, sink)?;
            crate::encode::encode_type_195(&raw const (*ptr).signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_associate_pq_evm_key_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAssociatePqEvmKeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<56, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 179])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_55(&raw const (*ptr).evm_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_recycle_alpha_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRecycleAlphaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 101])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).amount, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_burn_alpha_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBurnAlphaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 102])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).amount, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_pending_childkey_cooldown_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetPendingChildkeyCooldownArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 109])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).cooldown, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_remove_stake_full_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRemoveStakeFullLimitArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 103])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_119(&raw const (*ptr).limit_price, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_register_leased_network_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRegisterLeasedNetworkArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 110])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_196(&raw const (*ptr).emissions_share, field_depth, sink)?;
            crate::encode::encode_type_57(&raw const (*ptr).end_block, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_terminate_lease_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTerminateLeaseArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<38, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 111])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).lease_id, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_update_symbol_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUpdateSymbolArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 112])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).symbol, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_timelocked_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitTimelockedWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 113])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_192(&raw const (*ptr).commit, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).reveal_round, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).commit_reveal_version,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_coldkey_auto_stake_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetColdkeyAutoStakeHotkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 114])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_timelocked_mechanism_weights_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitTimelockedMechanismWeightsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 118])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_192(&raw const (*ptr).commit, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).reveal_round, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).commit_reveal_version,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_root_dissolve_network_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRootDissolveNetworkArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 120])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_claim_root_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorClaimRootArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 121])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_197(&raw const (*ptr).subnets, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_claim_root_with_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorClaimRootWithHotkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 148])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_stake_into_basket_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeIntoBasketArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<42, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 147])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount_staked, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_basket_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapBasketArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<54, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 150])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).amount, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_amount_out, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_basket_many_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapBasketManyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 151])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_199(&raw const (*ptr).legs, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_set_root_claim_threshold_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSetRootClaimThresholdArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 124])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).new_value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_announce_coldkey_swap_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAnnounceColdkeySwapArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 125])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).new_coldkey_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_announce_coldkey_swap_v2_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAnnounceColdkeySwapV2Args>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 155])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).new_coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_coldkey_announced_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapColdkeyAnnouncedArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 126])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).new_coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_dispute_coldkey_swap_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(7, 127, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_reset_coldkey_swap_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorResetColdkeySwapArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 128])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_reset_coldkey_swap_keep_locked_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorResetColdkeySwapKeepLockedArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 156])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_enable_voting_power_tracking_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEnableVotingPowerTrackingArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 129])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_disable_voting_power_tracking_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDisableVotingPowerTrackingArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 130])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_set_voting_power_ema_alpha_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSetVotingPowerEmaAlphaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 131])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).alpha, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_add_stake_burn_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAddStakeBurnArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 132])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount, field_depth, sink)?;
            crate::encode::encode_type_119(&raw const (*ptr).limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_add_stake_and_lock_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAddStakeAndLockArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 180])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount_staked, field_depth, sink)?;
            crate::encode::encode_type_119(&raw const (*ptr).limit_price, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).allow_partial, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_clear_coldkey_swap_announcement_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(7, 133, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_release_own_coldkey_swap_destination_reservation_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(7, 154, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_register_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRegisterLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 134])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).limit_price, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_auto_parent_delegation_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetAutoParentDelegationEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<35, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 135])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lock_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLockStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 136])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_move_lock_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMoveLockArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 137])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_perpetual_lock_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetPerpetualLockArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 138])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_tempo_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetTempoArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 139])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).tempo, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_activity_cutoff_factor_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetActivityCutoffFactorArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<8, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 140])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).factor_milli, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_trigger_epoch_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTriggerEpochArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 141])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_reject_locked_alpha_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetRejectLockedAlphaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 142])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_reject_staking_hotkey_growth_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetRejectStakingHotkeyGrowthArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 153])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_transfer_stake_and_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTransferStakeAndHotkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<110, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 143])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_coldkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).origin_hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).origin_netuid, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).destination_netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_add_collateral_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAddCollateralArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<52, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 144])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).limit_price, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_min_collateral_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetMinCollateralArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 145])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).min_locked, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_feed_tao_usd_price_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorFeedTaoUsdPriceArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 157])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).price, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mint_gamma_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMintGammaArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 166])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).amount, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).min_amount_out, field_depth, sink)?;
            crate::encode::encode_type_75(&raw const (*ptr).daily_spend_cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mint_gamma_with_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMintGammaWithStakeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 167])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).origin_hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_44(&raw const (*ptr).alpha_amount, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).min_amount_out, field_depth, sink)?;
            crate::encode::encode_type_75(&raw const (*ptr).daily_spend_cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_move_gamma_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMoveGammaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<76, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 160])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).origin_hotkey, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_close_gamma_deposit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCloseGammaDepositArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 161])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_gamma_deposit_daily_spend_cap_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetGammaDepositDailySpendCapArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 163])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_75(&raw const (*ptr).daily_spend_cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_spend_gamma_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSpendGammaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 168])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).service, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_deposit_gamma_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDepositGammaArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 175])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).amount, field_depth, sink)?;
            crate::encode::encode_type_75(&raw const (*ptr).daily_spend_cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_withdraw_gamma_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorWithdrawGammaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<44, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 176])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_transfer_gamma_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorTransferGammaArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 177])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).destination_coldkey, field_depth, sink)?;
            crate::encode::encode_type_81(&raw const (*ptr).origin_hotkey, field_depth, sink)?;
            crate::encode::encode_type_81(&raw const (*ptr).destination_hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_76(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_service_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetServiceArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 169])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_77(&raw const (*ptr).url, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_mech_weight_delegate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetMechWeightDelegateArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 170])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_81(&raw const (*ptr).delegate, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_set_mechanism_weights_for_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSetMechanismWeightsForArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 171])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).dests, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).weights, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_mechanism_weights_for_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitMechanismWeightsForArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<69, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 172])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).commit_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_reveal_mechanism_weights_for_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRevealMechanismWeightsForArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 173])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).uids, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).values, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).salt, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commit_timelocked_mechanism_weights_for_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorCommitTimelockedMechanismWeightsForArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 174])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_192(&raw const (*ptr).commit, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).reveal_round, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).commit_reveal_version,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_disassociate_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDisassociateHotkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[7, 178])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_subnet_owner_remark_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetOwnerRemarkArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 181])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).remark, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_redeem_basket_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorRedeemBasketArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 182])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_202(&raw const (*ptr).shares, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).min_tao_out, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_allow_coldkey_swap_from_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAllowColdkeySwapFromArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[7, 201])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_81(&raw const (*ptr).source_coldkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_batch_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityBatchArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_204(&raw const (*ptr).calls, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_as_derivative_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityAsDerivativeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_batch_all_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityBatchAllArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_204(&raw const (*ptr).calls, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_dispatch_as_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityDispatchAsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_205(&raw const (*ptr).as_origin, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_force_batch_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityForceBatchArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_204(&raw const (*ptr).calls, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_with_weight_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityWithWeightArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).weight, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_if_else_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityIfElseArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            let sub = (&raw const (*ptr).main).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            let sub = (&raw const (*ptr).fallback).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_dispatch_as_fallible_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityDispatchAsFallibleArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_205(&raw const (*ptr).as_origin, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_as_protected_derivative_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityAsProtectedDerivativeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_utility_as_safe_derivative_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorUtilityAsSafeDerivativeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[11, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_sudo_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSudoArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[12, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_sudo_unchecked_weight_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSudoUncheckedWeightArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[12, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).weight, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_set_key_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSetKeyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[12, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).new_, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_sudo_as_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoSudoAsArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[12, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).who, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_sudo_remove_key_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(12, 4, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_as_multi_threshold_1_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigAsMultiThreshold1Args>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_as_multi_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigAsMultiArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_210(&raw const (*ptr).maybe_timepoint, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).max_weight, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_approve_as_multi_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigApproveAsMultiArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_210(&raw const (*ptr).maybe_timepoint, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).call_hash, field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).max_weight, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_cancel_as_multi_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigCancelAsMultiArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_86(&raw const (*ptr).timepoint, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_poke_deposit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigPokeDepositArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_as_multi_threshold_1_safe_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigAsMultiThreshold1SafeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_as_multi_safe_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigAsMultiSafeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_210(&raw const (*ptr).maybe_timepoint, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).max_weight, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_approve_as_multi_safe_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigApproveAsMultiSafeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_210(&raw const (*ptr).maybe_timepoint, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).call_hash, field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).max_weight, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_cancel_as_multi_safe_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigCancelAsMultiSafeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_86(&raw const (*ptr).timepoint, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_multisig_poke_deposit_safe_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigPokeDepositSafeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[13, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).threshold, field_depth, sink)?;
            crate::encode::encode_type_183(&raw const (*ptr).other_signatories, field_depth, sink)?;
            crate::encode::encode_type_1(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_preimage_note_preimage_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageNotePreimageArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[14, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).bytes, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_preimage_unnote_preimage_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageUnnotePreimageArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[14, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_preimage_request_preimage_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageRequestPreimageArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[14, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_preimage_unrequest_preimage_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageUnrequestPreimageArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[14, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_preimage_ensure_updated_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageEnsureUpdatedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[14, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_52(&raw const (*ptr).hashes, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_schedule_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerScheduleArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[15, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).when, field_depth, sink)?;
            crate::encode::encode_type_213(&raw const (*ptr).maybe_periodic, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).priority, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_cancel_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerCancelArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[15, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).when, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).index, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_schedule_named_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerScheduleNamedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[15, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_1(&raw const (*ptr).id, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).when, field_depth, sink)?;
            crate::encode::encode_type_213(&raw const (*ptr).maybe_periodic, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).priority, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_cancel_named_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerCancelNamedArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[15, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_1(&raw const (*ptr).id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_schedule_after_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerScheduleAfterArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[15, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).after, field_depth, sink)?;
            crate::encode::encode_type_213(&raw const (*ptr).maybe_periodic, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).priority, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_schedule_named_after_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerScheduleNamedAfterArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[15, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_1(&raw const (*ptr).id, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).after, field_depth, sink)?;
            crate::encode::encode_type_213(&raw const (*ptr).maybe_periodic, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).priority, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_set_retry_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerSetRetryArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<15, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[15, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_89(&raw const (*ptr).task, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).retries, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).period, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_set_retry_named_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerSetRetryNamedArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<39, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[15, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_1(&raw const (*ptr).id, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).retries, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).period, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_cancel_retry_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerCancelRetryArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[15, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_89(&raw const (*ptr).task, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_scheduler_cancel_retry_named_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerCancelRetryNamedArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[15, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_1(&raw const (*ptr).id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_proxy_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyProxyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).real, field_depth, sink)?;
            crate::encode::encode_type_215(&raw const (*ptr).force_proxy_type, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_add_proxy_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyAddProxyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).delegate, field_depth, sink)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).delay, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_remove_proxy_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyRemoveProxyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).delegate, field_depth, sink)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).delay, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_remove_proxies_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(16, 3, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_create_pure_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyCreatePureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).delay, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_kill_pure_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyKillPureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).spawner, field_depth, sink)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            crate::encode::encode_type_143(&raw const (*ptr).height, field_depth, sink)?;
            crate::encode::encode_type_143(&raw const (*ptr).ext_index, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_announce_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyAnnounceArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).real, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_remove_announcement_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyRemoveAnnouncementArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).real, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_reject_announcement_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyRejectAnnouncementArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).delegate, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).call_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_proxy_announced_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyProxyAnnouncedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).delegate, field_depth, sink)?;
            crate::encode::encode_type_180(&raw const (*ptr).real, field_depth, sink)?;
            crate::encode::encode_type_215(&raw const (*ptr).force_proxy_type, field_depth, sink)?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(sub_nn.as_ptr().cast_const(), field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_poke_deposit_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(16, 10, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_set_real_pays_fee_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxySetRealPaysFeeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 11])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).delegate, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).pays_fee, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_create_protected_pure_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyCreateProtectedPureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 12])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).delay, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_create_safe_pure_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyCreateSafePureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 13])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).delay, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_proxy_kill_safe_pure_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyKillSafePureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[16, 14])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).spawner, field_depth, sink)?;
            crate::encode::encode_type_92(&raw const (*ptr).proxy_type, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).index, field_depth, sink)?;
            crate::encode::encode_type_143(&raw const (*ptr).height, field_depth, sink)?;
            crate::encode::encode_type_143(&raw const (*ptr).ext_index, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commitments_set_commitment_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsSetCommitmentArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[18, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_217(&raw const (*ptr).info, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commitments_set_max_space_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsSetMaxSpaceArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[18, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).new_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_commitments_set_commitment_to_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsSetCommitmentToArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[18, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).channel, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_217(&raw const (*ptr).info, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).max_burn, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_swap_legacy_authorities_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSwapLegacyAuthoritiesArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_347(&raw const (*ptr).new_authorities, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_schedule_legacy_grandpa_change_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsScheduleLegacyGrandpaChangeArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 59])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_349(&raw const (*ptr).next_authorities, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).in_blocks, field_depth, sink)?;
            crate::encode::encode_type_57(&raw const (*ptr).forced, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_swap_authorities_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSwapAuthoritiesArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 138])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_352(&raw const (*ptr).new_authorities, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_default_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetDefaultTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_47(&raw const (*ptr).default_take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tx_rate_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTxRateLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).tx_rate_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_serving_rate_limit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetServingRateLimitArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).serving_rate_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_difficulty_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinDifficultyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_difficulty, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_difficulty_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxDifficultyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).max_difficulty, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_weights_version_key_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetWeightsVersionKeyArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).weights_version_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_weights_set_rate_limit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetWeightsSetRateLimitArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(
                &raw const (*ptr).weights_set_rate_limit,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_adjustment_interval_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetAdjustmentIntervalArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).adjustment_interval,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_adjustment_alpha_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetAdjustmentAlphaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).adjustment_alpha, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_immunity_period_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetImmunityPeriodArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 13])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).immunity_period, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_allowed_weights_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinAllowedWeightsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 14])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).min_allowed_weights,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_allowed_uids_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxAllowedUidsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 15])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).max_allowed_uids, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_kappa_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetKappaArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 16])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).kappa, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_rho_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetRhoArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 17])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).rho, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_activity_cutoff_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetActivityCutoffArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 18])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).activity_cutoff, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_activity_cutoff_factor_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetActivityCutoffFactorArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<8, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 97])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).factor_milli, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_network_registration_allowed_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetNetworkRegistrationAllowedArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 19])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(
                &raw const (*ptr).registration_allowed,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_network_pow_registration_allowed_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetNetworkPowRegistrationAllowedArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 20])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(
                &raw const (*ptr).registration_allowed,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_target_registrations_per_interval_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetTargetRegistrationsPerIntervalArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 21])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).target_registrations_per_interval,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_burn_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinBurnArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 22])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).min_burn, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_burn_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxBurnArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 23])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).max_burn, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_difficulty_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetDifficultyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 24])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).difficulty, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_allowed_validators_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxAllowedValidatorsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 25])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).max_allowed_validators,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_bonds_moving_average_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBondsMovingAverageArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 26])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(
                &raw const (*ptr).bonds_moving_average,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_bonds_penalty_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBondsPenaltyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 60])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).bonds_penalty, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_registrations_per_block_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxRegistrationsPerBlockArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 27])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(
                &raw const (*ptr).max_registrations_per_block,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_owner_cut_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetOwnerCutArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 28])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).subnet_owner_cut, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_network_rate_limit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetNetworkRateLimitArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 29])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).rate_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tempo_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTempoArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 30])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).tempo, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_total_issuance_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTotalIssuanceArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 33])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_6(&raw const (*ptr).total_issuance, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_network_immunity_period_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetNetworkImmunityPeriodArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 35])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).immunity_period, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_network_min_lock_cost_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetNetworkMinLockCostArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 36])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_6(&raw const (*ptr).lock_cost, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_limit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetLimitArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 37])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).max_subnets, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_lock_reduction_interval_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetLockReductionIntervalArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 38])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).interval, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_rao_recycled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetRaoRecycledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 39])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).rao_recycled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_stake_threshold_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetStakeThresholdArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 42])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_stake, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_nominator_min_required_stake_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetNominatorMinRequiredStakeArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 43])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_stake, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tx_delegate_take_rate_limit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTxDelegateTakeRateLimitArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 45])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).tx_rate_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_delegate_take_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinDelegateTakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 46])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_childkey_take_per_subnet_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinChildkeyTakePerSubnetArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 93])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_47(&raw const (*ptr).take, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_reveal_weights_enabled_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetCommitRevealWeightsEnabledArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 49])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_liquid_alpha_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetLiquidAlphaEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 50])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_alpha_values_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetAlphaValuesArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<8, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 51])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).alpha_low, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).alpha_high, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_liquid_alpha_consensus_mode_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetLiquidAlphaConsensusModeArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 104])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_72(&raw const (*ptr).mode, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_epoch_consensus_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetEpochConsensusArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 111])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_73(&raw const (*ptr).mode, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_dissolve_network_schedule_duration_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetDissolveNetworkScheduleDurationArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 55])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).duration, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_reveal_weights_interval_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetCommitRevealWeightsIntervalArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 57])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).interval, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_evm_chain_id_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetEvmChainIdArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 58])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).chain_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_schedule_grandpa_change_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsScheduleGrandpaChangeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 139])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_34(&raw const (*ptr).next_authorities, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).in_blocks, field_depth, sink)?;
            crate::encode::encode_type_57(&raw const (*ptr).forced, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_toggle_transfer_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetToggleTransferArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 61])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).toggle, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_recycle_or_burn_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetRecycleOrBurnArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 80])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_354(&raw const (*ptr).recycle_or_burn, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_toggle_evm_precompile_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoToggleEvmPrecompileArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 62])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_97(&raw const (*ptr).precompile_id, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_moving_alpha_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetMovingAlphaArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 63])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_355(&raw const (*ptr).alpha, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_ema_price_halving_period_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetEmaPriceHalvingPeriodArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 65])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).ema_halving, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_alpha_sigmoid_steepness_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetAlphaSigmoidSteepnessArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 68])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_46(&raw const (*ptr).steepness, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_yuma3_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetYuma3EnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 69])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_bonds_reset_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBondsResetEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 70])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_sn_owner_hotkey_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSnOwnerHotkeyArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<36, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 67])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subtoken_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubtokenEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 66])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).subtoken_enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_reveal_version_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCommitRevealVersionArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 71])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).version, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_owner_immune_neuron_limit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetOwnerImmuneNeuronLimitArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 72])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).immune_neurons, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_ck_burn_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCkBurnArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 73])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).burn, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_admin_freeze_window_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetAdminFreezeWindowArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 74])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).window, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_owner_hparam_rate_limit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetOwnerHparamRateLimitArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 75])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).epochs, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_mechanism_count_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMechanismCountArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 76])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mechanism_count, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_mechanism_emission_split_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMechanismEmissionSplitArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 77])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_357(&raw const (*ptr).maybe_split, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_trim_to_max_allowed_uids_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoTrimToMaxAllowedUidsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 78])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).max_n, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_trim_null_uids_batch_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoTrimNullUidsBatchArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 112])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).target, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_allowed_uids_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinAllowedUidsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 79])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).min_allowed_uids, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tao_flow_cutoff_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTaoFlowCutoffArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 81])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_358(&raw const (*ptr).flow_cutoff, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tao_flow_normalization_exponent_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetTaoFlowNormalizationExponentArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 82])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_59(&raw const (*ptr).exponent, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_emission_bar_quantile_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetEmissionBarQuantileArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 100])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_59(&raw const (*ptr).quantile, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_emission_bar_rank_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetEmissionBarRankArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 102])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).rank, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_enable_flow_gate_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(19, 143, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_decay_rate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowDecayRateArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 144])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).blocks, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_maturity_rate_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowMaturityRateArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 145])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_cover_cap_bps_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowCoverCapBpsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 148])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_short_min_hold_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowShortMinHoldArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 149])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_pending_cover_bps_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowPendingCoverBpsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 150])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_burn_bonus_bps_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowBurnBonusBpsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 151])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_gate_temperature_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowGateTemperatureArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 153])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_59(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_price_maturity_lambda_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowPriceMaturityLambdaArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 154])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_59(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_price_gate_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetPriceGateEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 155])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_lock_bonus_bps_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowLockBonusBpsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 156])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_flow_price_liquidity_k_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetFlowPriceLiquidityKArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 164])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_emission_gate_exponent_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetEmissionGateExponentArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 101])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_59(&raw const (*ptr).exponent, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tao_flow_smoothing_factor_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTaoFlowSmoothingFactorArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 83])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).smoothing_factor, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_net_tao_flow_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetNetTaoFlowEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 91])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_mechanism_count_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxMechanismCountArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 88])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_80(
                &raw const (*ptr).max_mechanism_count,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_min_non_immune_uids_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinNonImmuneUidsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 84])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).min, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_start_call_delay_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetStartCallDelayArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 85])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).delay, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_coldkey_swap_announcement_delay_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetColdkeySwapAnnouncementDelayArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 86])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).duration, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_coldkey_swap_reannouncement_delay_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetColdkeySwapReannouncementDelayArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 87])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).duration, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_burn_half_life_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBurnHalfLifeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 89])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).burn_half_life, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_burn_increase_mult_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBurnIncreaseMultArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<20, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 90])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_59(&raw const (*ptr).burn_increase_mult, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_owner_cut_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetOwnerCutEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 92])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_owner_cut_auto_lock_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetOwnerCutAutoLockEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 95])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_emission_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetEmissionEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 94])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_collateral_lock_share_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCollateralLockShareArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 98])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).lock_share, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_collateral_drain_ratio_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCollateralDrainRatioArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<20, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 99])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_59(&raw const (*ptr).drain_ratio, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_min_trade_tao_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketMinTradeTaoArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 113])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_trade_rao, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_emission_weights_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetEmissionWeightsArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 114])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_186(&raw const (*ptr).uids, field_depth, sink)?;
            crate::encode::encode_type_74(&raw const (*ptr).values, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_concentration_cap_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketConcentrationCapArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 105])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_trading_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketTradingEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 106])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_trading_frozen_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketTradingFrozenArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<35, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 107])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).frozen, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_daily_turnover_cap_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketDailyTurnoverCapArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 108])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_liquidity_cap_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketLiquidityCapArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 109])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_claim_dust_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketClaimDustArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<28, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 110])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).row_cap_rao, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).row_bps, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).slice_rao, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).forfeit_cap_rao, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_hashed_accounts_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetHashedAccountsEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 115])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_epochs_per_block_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMaxEpochsPerBlockArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 96])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_2(
                &raw const (*ptr).max_epochs_per_block,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tao_usd_price_oracle_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTaoUsdPriceOracleArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 116])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_81(&raw const (*ptr).oracle, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_gamma_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetGammaEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 117])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_gamma_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetGammaEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 118])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_hashed_account_registration_deposit_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetHashedAccountRegistrationDepositArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 119])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_6(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_emission_weights_v2_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2Args>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 120])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_359(&raw const (*ptr).split, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_gamma_emission_whitelisted_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetSubnetGammaEmissionWhitelistedArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 121])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).whitelisted, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_max_timelocked_commits_per_hotkey_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetMaxTimelockedCommitsPerHotkeyArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 122])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).max_commits, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_trade_max_slippage_bps_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketTradeMaxSlippageBpsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 128])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).bps, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_trade_refill_blocks_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketTradeRefillBlocksArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 129])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).blocks, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_basket_trade_price_reference_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetBasketTradePriceReferenceArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 130])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_98(&raw const (*ptr).reference, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_burn_enabled_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCommitBurnEnabledArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<7, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 123])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).channel, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_burn_min_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCommitBurnMinArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<14, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 124])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).channel, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_burn_max_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCommitBurnMaxArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<14, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 125])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).channel, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_burn_half_life_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCommitBurnHalfLifeArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<8, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 126])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).channel, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_commit_burn_increase_mult_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetCommitBurnIncreaseMultArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<22, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 127])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_80(&raw const (*ptr).mecid, field_depth, sink)?;
            crate::encode::encode_type_2(&raw const (*ptr).channel, field_depth, sink)?;
            crate::encode::encode_type_59(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_subnet_emission_weights_rate_limit_encode(
    args: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorAdminUtilsSudoSetSubnetEmissionWeightsRateLimitArgs,
        >,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 131])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).rate_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_register_pq_authority_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsRegisterPqAuthorityArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 132])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).account, field_depth, sink)?;
            crate::encode::encode_type_36(&raw const (*ptr).aura, field_depth, sink)?;
            crate::encode::encode_type_363(&raw const (*ptr).aura_pop, field_depth, sink)?;
            crate::encode::encode_type_36(&raw const (*ptr).grandpa, field_depth, sink)?;
            crate::encode::encode_type_363(&raw const (*ptr).grandpa_pop, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_activate_pq_consensus_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsActivatePqConsensusArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 133])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_99(&raw const (*ptr).aura_from_slot, field_depth, sink)?;
            crate::encode::encode_type_4(
                &raw const (*ptr).grandpa_change_delay,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_364(
                &raw const (*ptr).expected_authorities,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_cancel_pq_consensus_activation_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(19, 134, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_force_activate_pq_consensus_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsForceActivatePqConsensusArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 135])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_99(&raw const (*ptr).aura_from_slot, field_depth, sink)?;
            crate::encode::encode_type_4(
                &raw const (*ptr).grandpa_change_delay,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_4(
                &raw const (*ptr).median_last_finalized,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_364(
                &raw const (*ptr).expected_authorities,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_clear_pq_authority_registrations_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(19, 136, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_remove_pq_authority_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsRemovePqAuthorityArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 137])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_36(&raw const (*ptr).aura, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_pool_liquidity_tax_bps_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetPoolLiquidityTaxBpsArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 140])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).bps, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_staker_yield_half_life_blocks_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetStakerYieldHalfLifeBlocksArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 141])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).blocks, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_tao_removal_mode_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetTaoRemovalModeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[19, 142])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_82(&raw const (*ptr).mode, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_weight_fee_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetWeightFeeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 157])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).parts, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_length_fee_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetLengthFeeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 158])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).parts, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_minimum_fee_multiplier_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetMinimumFeeMultiplierArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<18, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 160])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_367(&raw const (*ptr).multiplier, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_default_swap_fee_rate_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetDefaultSwapFeeRateArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 161])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).rate, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_coldkey_swap_cost_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetColdkeySwapCostArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 162])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_6(&raw const (*ptr).cost, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_admin_utils_sudo_set_hotkey_swap_cost_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsSudoSetHotkeySwapCostArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[19, 163])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_6(&raw const (*ptr).cost, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_enter_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(20, 0, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_force_enter_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(20, 1, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_extend_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(20, 2, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_force_extend_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(20, 3, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_force_exit_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(20, 4, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_force_slash_deposit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeModeForceSlashDepositArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<38, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[20, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).account, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).block, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_release_deposit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeModeReleaseDepositArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<38, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[20, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).account, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).block, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_safe_mode_force_release_deposit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeModeForceReleaseDepositArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<38, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[20, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).account, field_depth, sink)?;
            crate::encode::encode_type_4(&raw const (*ptr).block, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_ethereum_transact_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumTransactArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[21, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_370(&raw const (*ptr).transaction, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_withdraw_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmWithdrawArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<30, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[22, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_6(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_call_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmCallArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[22, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_55(&raw const (*ptr).target, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).input, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).max_fee_per_gas, field_depth, sink)?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_385(&raw const (*ptr).nonce, field_depth, sink)?;
            crate::encode::encode_type_386(&raw const (*ptr).access_list, field_depth, sink)?;
            crate::encode::encode_type_381(
                &raw const (*ptr).authorization_list,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_create_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmCreateArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[22, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).init, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).max_fee_per_gas, field_depth, sink)?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_385(&raw const (*ptr).nonce, field_depth, sink)?;
            crate::encode::encode_type_386(&raw const (*ptr).access_list, field_depth, sink)?;
            crate::encode::encode_type_381(
                &raw const (*ptr).authorization_list,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_create2_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmCreate2Args>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[22, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).init, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).salt, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).max_fee_per_gas, field_depth, sink)?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_385(&raw const (*ptr).nonce, field_depth, sink)?;
            crate::encode::encode_type_386(&raw const (*ptr).access_list, field_depth, sink)?;
            crate::encode::encode_type_381(
                &raw const (*ptr).authorization_list,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_set_whitelist_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmSetWhitelistArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[22, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_388(&raw const (*ptr).new_, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_disable_whitelist_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmDisableWhitelistArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[22, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).disabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_evm_deposit_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmDepositArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[22, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_119(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_base_fee_set_base_fee_per_gas_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBaseFeeSetBaseFeePerGasArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[25, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_114(&raw const (*ptr).fee, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_base_fee_set_elasticity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorBaseFeeSetElasticityArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[25, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_116(&raw const (*ptr).elasticity, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_drand_write_pulse_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDrandWritePulseArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[26, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_391(&raw const (*ptr).pulses_payload, field_depth, sink)?;
            crate::encode::encode_type_397(&raw const (*ptr).signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_drand_set_beacon_config_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDrandSetBeaconConfigArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[26, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_402(&raw const (*ptr).config_payload, field_depth, sink)?;
            crate::encode::encode_type_397(&raw const (*ptr).signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_drand_set_oldest_stored_round_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorDrandSetOldestStoredRoundArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[26, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).oldest_round, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_create_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanCreateArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_182(&raw const (*ptr).deposit, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).min_contribution, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).cap, field_depth, sink)?;
            crate::encode::encode_type_143(&raw const (*ptr).end, field_depth, sink)?;
            crate::encode::encode_type_407(&raw const (*ptr).call, field_depth, sink)?;
            crate::encode::encode_type_81(&raw const (*ptr).target_address, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_contribute_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanContributeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).amount, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_withdraw_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanWithdrawArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_finalize_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanFinalizeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_refund_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanRefundArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_dissolve_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanDissolveArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_update_min_contribution_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanUpdateMinContributionArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            crate::encode::encode_type_182(
                &raw const (*ptr).new_min_contribution,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_update_end_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanUpdateEndArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            crate::encode::encode_type_143(&raw const (*ptr).new_end, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_update_cap_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanUpdateCapArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).new_cap, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_crowdloan_set_max_contribution_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanSetMaxContributionArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[27, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_143(&raw const (*ptr).crowdloan_id, field_depth, sink)?;
            crate::encode::encode_type_119(
                &raw const (*ptr).new_max_contribution,
                field_depth,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_set_fee_rate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapSetFeeRateArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_43(&raw const (*ptr).rate, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_set_default_fee_rate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapSetDefaultFeeRateArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_43(&raw const (*ptr).rate, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_clear_fee_rate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapClearFeeRateArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_toggle_user_liquidity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapToggleUserLiquidityArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<5, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).enable, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_add_liquidity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapAddLiquidityArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<52, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_409(&raw const (*ptr).tick_low, field_depth, sink)?;
            crate::encode::encode_type_409(&raw const (*ptr).tick_high, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).liquidity, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_remove_liquidity_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapRemoveLiquidityArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<52, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_411(&raw const (*ptr).position_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_modify_position_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapModifyPositionArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<60, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[28, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_411(&raw const (*ptr).position_id, field_depth, sink)?;
            crate::encode::encode_type_412(&raw const (*ptr).liquidity_delta, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_swap_disable_lp_encode(
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe { crate::support::publish_fixed_empty(28, 5, out) })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_call_old_weight_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsCallOldWeightArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_13(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_15(&raw const (*ptr).data, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_instantiate_with_code_old_weight_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorContractsInstantiateWithCodeOldWeightArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_13(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_15(&raw const (*ptr).code, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).data, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).salt, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_instantiate_old_weight_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsInstantiateOldWeightArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_13(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_14(&raw const (*ptr).code_hash, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).data, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).salt, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_upload_code_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsUploadCodeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_15(&raw const (*ptr).code, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_415(&raw const (*ptr).determinism, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_remove_code_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsRemoveCodeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[29, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).code_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_set_code_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsSetCodeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).code_hash, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_call_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsCallArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_180(&raw const (*ptr).dest, field_depth, sink)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_15(&raw const (*ptr).data, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_instantiate_with_code_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsInstantiateWithCodeArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_15(&raw const (*ptr).code, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).data, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).salt, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_instantiate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsInstantiateArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_182(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_12(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_414(
                &raw const (*ptr).storage_deposit_limit,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_14(&raw const (*ptr).code_hash, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).data, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).salt, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_contracts_migrate_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsMigrateArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[29, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_12(&raw const (*ptr).weight_limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_announce_next_key_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMevShieldAnnounceNextKeyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[30, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_417(&raw const (*ptr).enc_key, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_submit_encrypted_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMevShieldSubmitEncryptedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[30, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_192(&raw const (*ptr).ciphertext, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_store_encrypted_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMevShieldStoreEncryptedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[30, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_419(&raw const (*ptr).encrypted_call, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_set_max_pending_extrinsics_number_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorMevShieldSetMaxPendingExtrinsicsNumberArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[30, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_set_on_initialize_weight_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMevShieldSetOnInitializeWeightArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[30, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_set_stored_extrinsic_lifetime_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorMevShieldSetStoredExtrinsicLifetimeArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[30, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_mev_shield_set_max_extrinsic_weight_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorMevShieldSetMaxExtrinsicWeightArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[30, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_7(&raw const (*ptr).value, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_limit_orders_execute_orders_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersExecuteOrdersArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[32, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_421(&raw const (*ptr).orders, field_depth, sink)?;
            crate::encode::encode_type_10(&raw const (*ptr).should_fail, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_limit_orders_execute_batched_orders_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersExecuteBatchedOrdersArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[32, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_421(&raw const (*ptr).orders, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_limit_orders_cancel_order_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersCancelOrderArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[32, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_423(&raw const (*ptr).order, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_limit_orders_set_pallet_status_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersSetPalletStatusArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[32, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_limit_orders_prune_linked_output_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersPruneLinkedOutputArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<34, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[32, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_14(&raw const (*ptr).order_id, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_limit_orders_authorize_order_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersAuthorizeOrderArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[32, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_423(&raw const (*ptr).order, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_hashed_accounts_register_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsRegisterArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[33, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_435(&raw const (*ptr).descriptor, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_hashed_accounts_check_registered_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsCheckRegisteredArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[33, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_435(&raw const (*ptr).descriptor, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_hashed_accounts_register_derived_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsRegisterDerivedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[33, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_438(&raw const (*ptr).descriptor, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_hashed_accounts_register_derived_sponsored_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsRegisterDerivedSponsoredArgs>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[33, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_438(&raw const (*ptr).descriptor, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).deposit_payer, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_hashed_accounts_check_derived_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsCheckDerivedArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[33, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_438(&raw const (*ptr).descriptor, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_hashed_accounts_check_registration_deposit_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsCheckRegistrationDepositArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<10, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[33, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_6(&raw const (*ptr).max_deposit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_migrate_with_proof_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysMigrateWithProofArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_436(&raw const (*ptr).descriptor, field_depth, sink)?;
            crate::encode::encode_type_441(&raw const (*ptr).proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_bind_with_ec_signature_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysBindWithEcSignatureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_131(&raw const (*ptr).scheme, field_depth, sink)?;
            crate::encode::encode_type_400(&raw const (*ptr).pq_public, field_depth, sink)?;
            crate::encode::encode_type_363(&raw const (*ptr).pq_signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_migrate_with_seed_proof_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysMigrateWithSeedProofArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_442(&raw const (*ptr).statement, field_depth, sink)?;
            crate::encode::encode_type_436(&raw const (*ptr).descriptor, field_depth, sink)?;
            crate::encode::encode_type_441(&raw const (*ptr).proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_migrate_h160_with_proof_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysMigrateH160WithProofArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_436(&raw const (*ptr).descriptor, field_depth, sink)?;
            crate::encode::encode_type_441(&raw const (*ptr).proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_migrate_with_commitment_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysMigrateWithCommitmentArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 7])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_132(&raw const (*ptr).commitment, field_depth, sink)?;
            crate::encode::encode_type_441(&raw const (*ptr).proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_bind_with_commitment_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysBindWithCommitmentArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 8])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_132(&raw const (*ptr).commitment, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_migrate_with_seed_commitment_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysMigrateWithSeedCommitmentArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 9])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_0(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_442(&raw const (*ptr).statement, field_depth, sink)?;
            crate::encode::encode_type_132(&raw const (*ptr).commitment, field_depth, sink)?;
            crate::encode::encode_type_441(&raw const (*ptr).proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_migrate_h160_with_commitment_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysMigrateH160WithCommitmentArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 10])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_132(&raw const (*ptr).commitment, field_depth, sink)?;
            crate::encode::encode_type_441(&raw const (*ptr).proof, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_bind_h160_with_commitment_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysBindH160WithCommitmentArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 11])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_132(&raw const (*ptr).commitment, field_depth, sink)?;
            crate::encode::encode_type_195(&raw const (*ptr).eth_signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_set_ec_frozen_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysSetEcFrozenArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[34, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).frozen, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_bind_h160_with_ec_signature_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysBindH160WithEcSignatureArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).address, field_depth, sink)?;
            crate::encode::encode_type_131(&raw const (*ptr).scheme, field_depth, sink)?;
            crate::encode::encode_type_400(&raw const (*ptr).pq_public, field_depth, sink)?;
            crate::encode::encode_type_195(&raw const (*ptr).eth_signature, field_depth, sink)?;
            crate::encode::encode_type_399(&raw const (*ptr).pq_signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_evm_call_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysEvmCallArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 6])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_55(&raw const (*ptr).target, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).input, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).max_fee_per_gas, field_depth, sink)?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_386(&raw const (*ptr).access_list, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_evm_create_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysEvmCreateArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 12])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).init, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).max_fee_per_gas, field_depth, sink)?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_386(&raw const (*ptr).access_list, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_evm_create2_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysEvmCreate2Args>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 13])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_55(&raw const (*ptr).source, field_depth, sink)?;
            crate::encode::encode_type_15(&raw const (*ptr).init, field_depth, sink)?;
            crate::encode::encode_type_14(&raw const (*ptr).salt, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).value, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).gas_limit, field_depth, sink)?;
            crate::encode::encode_type_114(&raw const (*ptr).max_fee_per_gas, field_depth, sink)?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                field_depth,
                sink,
            )?;
            crate::encode::encode_type_386(&raw const (*ptr).access_list, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_governance_recover_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysGovernanceRecoverArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 14])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_443(&raw const (*ptr).target, field_depth, sink)?;
            crate::encode::encode_type_131(&raw const (*ptr).scheme, field_depth, sink)?;
            crate::encode::encode_type_400(&raw const (*ptr).pq_public, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_pq_keys_bind_sudo_pq_key_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysBindSudoPqKeyArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[34, 15])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_131(&raw const (*ptr).scheme, field_depth, sink)?;
            crate::encode::encode_type_400(&raw const (*ptr).pq_public, field_depth, sink)?;
            crate::encode::encode_type_363(&raw const (*ptr).pq_signature, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_open_short_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingOpenShortArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<28, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 0])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).q, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).collateral, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_tao_out, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_close_short_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingCloseShortArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 1])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).max_tao_in, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_open_long_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingOpenLongArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<52, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 2])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).lifted_tao, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).collateral_alpha, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_close_long_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingCloseLongArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 3])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_is_shorting_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetIsShortingEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 10])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_short_params_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetShortParamsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<14, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 11])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_136(&raw const (*ptr).params, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_lending_params_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetLendingParamsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<26, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 12])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_137(&raw const (*ptr).params, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_is_longing_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetIsLongingEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 14])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_long_params_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetLongParamsArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<22, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 15])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_138(&raw const (*ptr).params, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_open_buy_long_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingOpenBuyLongArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<60, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 4])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).lifted_tao, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).collateral_alpha, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_alpha_out, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_close_buy_long_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingCloseBuyLongArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<4, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 5])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_close_buy_long_v2_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingCloseBuyLongV2Args>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<12, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 22])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).max_tao_in, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_is_buy_longing_enabled_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetIsBuyLongingEnabledArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<3, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 16])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_10(&raw const (*ptr).enabled, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_short_funding_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetShortFundingArgs>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {
            sink.write_bytes(&[35, 17])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_139(&raw const (*ptr).kind, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_max_positions_per_holder_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingSetMaxPositionsPerHolderArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 21])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).limit, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_short_yield_per_root_proportion_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorLendingSetShortYieldPerRootProportionArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 18])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).multiplier, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_set_long_yield_per_root_proportion_encode(
    args: Option<
        core::ptr::NonNull<crate::types::BtSubtensorLendingSetLongYieldPerRootProportionArgs>,
    >,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<6, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 19])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_4(&raw const (*ptr).multiplier, field_depth, sink)?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_lending_open_short_with_root_stake_encode(
    args: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingOpenShortWithRootStakeArgs>>,
    out: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_fixed::<60, _, _>(args, out, |ptr, sink| {
            sink.write_bytes(&[35, 20])?;
            let field_depth = bittensor_metadata::depth::Depth::ROOT
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?
                .descend()
                .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
            crate::encode::encode_type_42(&raw const (*ptr).netuid, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).q, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).collateral, field_depth, sink)?;
            crate::encode::encode_type_7(&raw const (*ptr).min_tao_out, field_depth, sink)?;
            crate::encode::encode_type_0(&raw const (*ptr).hotkey, field_depth, sink)?;
            Ok(())
        })
    })
}
