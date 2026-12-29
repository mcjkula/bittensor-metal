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
            |b| crate::skip::skip_type_148(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_148(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_443(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_443(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_37(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_37(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_462(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_462(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_39(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_39(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_40(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_40(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_555(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_555(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_81(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_81(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_556(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_556(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_82(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_82(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_557(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_557(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_83(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_83(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_561(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_561(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_85(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_85(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_570(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_570(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_86(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_86(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_578(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_578(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_89(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_89(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_587(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_587(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_92(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_92(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_600(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_600(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_94(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_94(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_601(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_601(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_97(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_97(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_603(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_603(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_99(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_99(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_619(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_619(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_108(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_108(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_622(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_622(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_110(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_110(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_114(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_114(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_623(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_623(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_115(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_115(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_626(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_626(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_117(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_117(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_630(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_630(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_118(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_118(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_650(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_650(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_121(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_121(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_652(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_652(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_122(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_122(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_662(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_662(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_126(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_126(b, bittensor_metadata::depth::Depth::ROOT, out),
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
            |b| crate::skip::skip_type_666(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_666(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}
