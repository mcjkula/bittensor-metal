//! Pallet event and error decoders.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_system_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_23(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_23(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_system_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSystemError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_161(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_161(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_grandpa_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorGrandpaEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_33(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_33(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_grandpa_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorGrandpaError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_476(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_476(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_balances_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_38(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_38(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_balances_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancesError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_495(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_495(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_transaction_payment_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_40(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_40(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_41(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_41(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_592(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_592(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_utility_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorUtilityEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_83(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_83(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_utility_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorUtilityError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_593(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_593(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_sudo_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_84(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_84(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_sudo_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSudoError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_594(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_594(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_multisig_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_85(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_85(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_multisig_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_598(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_598(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_preimage_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_87(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_87(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_preimage_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPreimageError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_607(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_607(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_scheduler_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_88(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_88(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_scheduler_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_615(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_615(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_proxy_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorProxyEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_91(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_91(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_proxy_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorProxyError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_624(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_624(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_commitments_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_94(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_94(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_commitments_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_637(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_637(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_admin_utils_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_96(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_96(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_admin_utils_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAdminUtilsError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_648(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_648(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_safe_mode_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeModeEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_100(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_100(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_safe_mode_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeModeError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_650(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_650(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_ethereum_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_102(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_102(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_ethereum_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_666(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_666(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_evm_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_111(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_111(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_evm_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_669(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_669(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_base_fee_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBaseFeeEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_113(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_113(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_drand_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDrandEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_117(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_117(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_drand_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDrandError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_670(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_670(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_crowdloan_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_118(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_118(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_crowdloan_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_673(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_673(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_swap_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorSwapEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_120(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_120(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_swap_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubtensorSwapError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_677(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_677(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_contracts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_121(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_121(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_contracts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_697(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_697(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_mev_shield_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorShieldEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_124(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_124(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_mev_shield_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorShieldError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_699(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_699(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_limit_orders_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_125(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_125(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_limit_orders_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLimitOrdersError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_709(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_709(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_hashed_accounts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_129(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_129(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_hashed_accounts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_714(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_714(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_pq_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_130(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_130(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_pq_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPqKeysError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_717(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_717(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_lending_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingEvent>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_135(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_135(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_error_lending_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_737(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_737(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}
