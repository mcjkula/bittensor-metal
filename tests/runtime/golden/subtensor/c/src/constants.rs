//! Embedded pallet constant and custom value decoders.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_system_block_weights_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockWeights>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[
        0xC2, 0xA0, 0xE7, 0x66, 0x00, 0x0B, 0x00, 0x40, 0x94, 0x52, 0xA3, 0x03, 0x13, 0xFF, 0xFF,
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x22, 0x61, 0xC9, 0x19, 0x00, 0x01, 0x0B, 0xB8, 0x37,
        0xA1, 0x55, 0x5D, 0x02, 0x13, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0xA6, 0x01, 0x0B,
        0x00, 0x30, 0xEF, 0x7D, 0xBA, 0x02, 0x13, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xBF,
        0x01, 0x00, 0x00, 0x22, 0x61, 0xC9, 0x19, 0x00, 0x01, 0x0B, 0xB8, 0x47, 0x46, 0x2A, 0x46,
        0x03, 0x13, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0xE6, 0x01, 0x0B, 0x00, 0x40, 0x94,
        0x52, 0xA3, 0x03, 0x13, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01, 0x07, 0x00,
        0x10, 0xA5, 0xD4, 0xE8, 0x13, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x22, 0x61,
        0xC9, 0x19, 0x00, 0x00, 0x00, 0x00,
    ];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_149(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_149(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_system_block_length_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockLength>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x78, 0x00, 0x00, 0x00, 0xA0, 0x00, 0x00, 0x00, 0xA0, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_153(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_153(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_system_block_hash_count_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x60, 0x09, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_system_db_weight_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRuntimeDbWeight>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[
        0x40, 0x78, 0x7D, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00,
        0x00,
    ];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_155(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_155(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_system_version_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRuntimeVersion>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[
        0x38, 0x6E, 0x6F, 0x64, 0x65, 0x2D, 0x73, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x6F, 0x72,
        0x38, 0x6E, 0x6F, 0x64, 0x65, 0x2D, 0x73, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x6F, 0x72,
        0x01, 0x00, 0x00, 0x00, 0x5F, 0x02, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x78, 0xDF, 0x6A,
        0xCB, 0x68, 0x99, 0x07, 0x60, 0x9B, 0x05, 0x00, 0x00, 0x00, 0x37, 0xE3, 0x97, 0xFC, 0x7C,
        0x91, 0xF5, 0xE4, 0x02, 0x00, 0x00, 0x00, 0x40, 0xFE, 0x3A, 0xD4, 0x01, 0xF8, 0x95, 0x9A,
        0x06, 0x00, 0x00, 0x00, 0xFB, 0xC5, 0x77, 0xB9, 0xD7, 0x47, 0xEF, 0xD6, 0x01, 0x00, 0x00,
        0x00, 0xD2, 0xBC, 0x98, 0x97, 0xEE, 0xD0, 0x8F, 0x15, 0x03, 0x00, 0x00, 0x00, 0xF7, 0x8B,
        0x27, 0x8B, 0xE5, 0x3F, 0x45, 0x4C, 0x02, 0x00, 0x00, 0x00, 0xDD, 0x71, 0x8D, 0x5C, 0xC5,
        0x32, 0x62, 0xD4, 0x01, 0x00, 0x00, 0x00, 0x2E, 0xE4, 0x1C, 0x83, 0x36, 0x78, 0x5A, 0x43,
        0x03, 0x00, 0x00, 0x00, 0x2E, 0x4E, 0xAB, 0x44, 0xC4, 0xB4, 0xCA, 0xAE, 0x03, 0x00, 0x00,
        0x00, 0xAB, 0x3C, 0x05, 0x72, 0x29, 0x1F, 0xEB, 0x8B, 0x01, 0x00, 0x00, 0x00, 0xED, 0x99,
        0xC5, 0xAC, 0xB2, 0x5E, 0xED, 0xF5, 0x03, 0x00, 0x00, 0x00, 0xBC, 0x9D, 0x89, 0x90, 0x4F,
        0x5B, 0x92, 0x3F, 0x01, 0x00, 0x00, 0x00, 0x37, 0xC8, 0xBB, 0x13, 0x50, 0xA9, 0xA2, 0xA8,
        0x04, 0x00, 0x00, 0x00, 0xF3, 0xFF, 0x14, 0xD5, 0xAB, 0x52, 0x70, 0x59, 0x03, 0x00, 0x00,
        0x00, 0x58, 0x22, 0x11, 0xF6, 0x5B, 0xB1, 0x4B, 0x89, 0x06, 0x00, 0x00, 0x00, 0xE6, 0x5B,
        0x00, 0xE4, 0x6C, 0xED, 0xD0, 0xAA, 0x02, 0x00, 0x00, 0x00, 0x68, 0xB6, 0x6B, 0xA1, 0x22,
        0xC9, 0x3F, 0xA7, 0x02, 0x00, 0x00, 0x00, 0x42, 0xE6, 0x2B, 0xE4, 0xA3, 0x9E, 0x5B, 0x60,
        0x01, 0x00, 0x00, 0x00, 0x80, 0x6D, 0xF4, 0xCC, 0xAA, 0x9E, 0xD4, 0x85, 0x01, 0x00, 0x00,
        0x00, 0x83, 0x75, 0x10, 0x4B, 0x29, 0x9B, 0x74, 0xC5, 0x05, 0x00, 0x00, 0x00, 0x5D, 0x1F,
        0xBF, 0xBE, 0x85, 0x2F, 0x28, 0x07, 0x01, 0x00, 0x00, 0x00, 0xC6, 0x88, 0x6E, 0x2F, 0x8E,
        0x59, 0x8B, 0x0A, 0x02, 0x00, 0x00, 0x00, 0x43, 0x58, 0x0A, 0xBF, 0xF6, 0xBA, 0xAB, 0x45,
        0x06, 0x00, 0x00, 0x00, 0x29, 0x28, 0x08, 0xEC, 0x5D, 0x0C, 0x89, 0x0B, 0x03, 0x00, 0x00,
        0x00, 0xC0, 0xDE, 0x49, 0x84, 0xD1, 0x12, 0xF3, 0xB4, 0x01, 0x00, 0x00, 0x00, 0x35, 0xCD,
        0x62, 0x3A, 0x4E, 0x02, 0xBB, 0x0D, 0x01, 0x00, 0x00, 0x00, 0xCB, 0xCA, 0x25, 0xE3, 0x9F,
        0x14, 0x23, 0x87, 0x02, 0x00, 0x00, 0x00, 0x4F, 0xD0, 0x44, 0xC5, 0xAC, 0xF6, 0xFD, 0x0B,
        0x02, 0x00, 0x00, 0x00, 0xA8, 0xB0, 0x93, 0xE6, 0x50, 0x8D, 0x9E, 0x9C, 0x01, 0x00, 0x00,
        0x00, 0x1C, 0x45, 0x85, 0xBD, 0x5C, 0x70, 0x72, 0x02, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00,
        0x00, 0x00, 0x01,
    ];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_156(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_156(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_system_ss58_prefix_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x2A, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_timestamp_minimum_period_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x70, 0x17, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_aura_slot_duration_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE0, 0x2E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_grandpa_max_authorities_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x20, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_grandpa_max_nominators_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x14, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_grandpa_max_set_id_session_entries_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_balances_existential_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xF4, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_balances_max_locks_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_balances_max_reserves_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_balances_max_freezes_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_transaction_payment_operational_fee_multiplier_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x05];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_2(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_2(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_issuance_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_allowed_weights_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x04];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_emission_value_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_tempo_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x68, 0x01];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_difficulty_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x96, 0x98, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_difficulty_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x3F];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_difficulty_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x96, 0x98, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_rao_recycled_for_registration_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_burn_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_burn_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xE8, 0x76, 0x48, 0x17, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_burn_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x20, 0xA1, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_stake_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x84, 0x1E, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_transfer_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xA0, 0x86, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_min_burn_upper_bound_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xCA, 0x9A, 0x3B, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_max_burn_lower_bound_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_min_tempo_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x68, 0x01];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_max_tempo_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE0, 0xC4];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_min_activity_cutoff_factor_milli_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_max_activity_cutoff_factor_milli_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x50, 0xC3, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_adjustment_interval_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x64, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_bonds_moving_average_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xA0, 0xBB, 0x0D, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_bonds_penalty_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xFF, 0xFF];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_bonds_reset_on_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_target_registrations_per_interval_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x02, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_rho_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x0A, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_alpha_sigmoid_steepness_decode(
    out_value: Option<core::ptr::NonNull<i16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE8, 0x03];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_46(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_46(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_kappa_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xFF, 0x7F];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_allowed_uids_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x40, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_allowed_uids_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x01];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_validator_prune_len_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_scaling_law_power_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_immunity_period_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x10];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_activity_cutoff_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x88, 0x13];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_registrations_per_block_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x01, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_pruning_score_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xFF, 0xFF];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_allowed_validators_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_default_delegate_take_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x14, 0x2E];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_delegate_take_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_default_child_key_take_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_min_child_key_take_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_child_key_take_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x14, 0x2E];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_weights_version_key_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_serving_rate_limit_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_tx_rate_limit_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_tx_delegate_take_rate_limit_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xC0, 0x4B, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_tx_child_key_take_rate_limit_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xC0, 0x4B, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_adjustment_alpha_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_network_immunity_period_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0xC6, 0x13, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_network_min_lock_cost_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x10, 0xA5, 0xD4, 0xE8, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_subnet_owner_cut_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x14, 0x2E];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_network_lock_reduction_interval_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xC0, 0x89, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_network_rate_limit_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x20, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_key_swap_cost_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_alpha_high_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x66, 0xE6];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_alpha_low_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x33, 0xB3];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_liquid_alpha_on_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_yuma3_on_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_coldkey_swap_announcement_delay_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xA0, 0x8C, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_coldkey_swap_reannouncement_delay_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x20, 0x1C, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_dissolve_network_schedule_duration_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xA0, 0x8C, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_tao_weight_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xFC, 0x62, 0xE0, 0x3E, 0xFA, 0x3C, 0x7C, 0x0D];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_ema_price_halving_period_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x13, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_start_call_delay_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_key_swap_on_subnet_cost_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x40, 0x42, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hotkey_swap_on_subnet_interval_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x20, 0x1C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_lease_dividends_distribution_interval_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x64, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_max_immune_uids_percentage_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPercent>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x50];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_196(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_196(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_subtensor_pallet_id_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPalletId>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x73, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x72];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_591(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_591(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_burn_account_id_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPalletId>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x62, 0x75, 0x72, 0x6E, 0x74, 0x6E, 0x73, 0x72];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_591(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_591(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_initial_max_epochs_per_block_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x02];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_2(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_2(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_utility_batched_calls_limit_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xAA, 0x2A, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_multisig_deposit_base_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x29, 0xDE, 0x07, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_multisig_deposit_factor_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x48, 0xE8, 0x01, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_multisig_max_signatories_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x64, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_scheduler_maximum_weight_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorWeight>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[
        0x0B, 0x00, 0x00, 0xDD, 0x0E, 0xE9, 0x02, 0x13, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC,
        0xCC,
    ];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_12(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_12(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_scheduler_max_scheduled_per_block_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_proxy_proxy_deposit_base_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x87, 0x93, 0x03, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_proxy_proxy_deposit_factor_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x40, 0x8A, 0xF7, 0x01, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_proxy_max_proxies_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x14, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_proxy_max_pending_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x4B, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_proxy_announcement_deposit_base_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x51, 0x25, 0x02, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_proxy_announcement_deposit_factor_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x99, 0x0D, 0x04, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_commitments_max_fields_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x03, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_commitments_initial_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_commitments_field_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_safe_mode_enter_duration_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_safe_mode_extend_duration_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_safe_mode_enter_deposit_amount_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_119(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_119(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_safe_mode_extend_deposit_amount_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_119(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_119(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_safe_mode_release_delay_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptU32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_57(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_57(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_evm_native_deposit_supported_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x01];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_drand_unsigned_priority_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_drand_http_fetch_timeout_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_pallet_id_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPalletId>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x62, 0x74, 0x2F, 0x63, 0x6C, 0x6F, 0x61, 0x6E];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_591(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_591(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_minimum_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xE4, 0x0B, 0x54, 0x02, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_absolute_minimum_contribution_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xE1, 0xF5, 0x05, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_minimum_block_duration_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE0, 0xC4, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_maximum_block_duration_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x97, 0x06, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_refund_contributors_limit_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x32, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_crowdloan_max_contributors_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xF4, 0x01, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_swap_protocol_id_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPalletId>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x74, 0x65, 0x6E, 0x2F, 0x73, 0x77, 0x61, 0x70];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_591(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_591(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_swap_max_fee_rate_decode(
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x10, 0x27];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_swap_minimum_liquidity_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_swap_minimum_reserve_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorNonZeroU64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x40, 0x42, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_676(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_676(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_schedule_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedule>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[
        0x04, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x80, 0x60, 0xEA, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xEB, 0x04, 0x00, 0x00,
    ];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_686(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_686(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_deposit_per_byte_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x1E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_default_deposit_limit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x2C, 0xE1, 0x01, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_deposit_per_item_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x4B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_code_hash_lockup_deposit_percent_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerbill>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xA3, 0xE1, 0x11];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_425(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_425(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_max_code_len_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x02, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_max_storage_key_len_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x80, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_max_transient_storage_size_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x10, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_max_delegate_dependencies_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x20, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_unsafe_unstable_interface_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_max_debug_buffer_len_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x20, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_environment_decode()
-> bittensor_c::status::Status {
    bittensor_c::status::Status::Ok
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_contracts_api_version_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorApiVersion>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x04, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_696(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_696(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_limit_orders_max_orders_per_batch_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x64, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_limit_orders_pallet_id_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPalletId>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x62, 0x74, 0x2F, 0x6C, 0x69, 0x6D, 0x69, 0x74];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_591(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_591(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_limit_orders_pallet_hotkey_decode(
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[
        0x6D, 0x6F, 0x64, 0x6C, 0x62, 0x74, 0x2F, 0x6C, 0x6D, 0x68, 0x6B, 0x79, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_limit_orders_linked_output_ttl_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xB0, 0xF8, 0x9E, 0x03, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hashed_accounts_registration_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xC2, 0xEB, 0x0B, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hashed_accounts_ml_dsa_registration_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xC2, 0xEB, 0x0B, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hashed_accounts_derived_registration_deposit_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0xC2, 0xEB, 0x0B, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hashed_accounts_mldsa_account_profiles_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBytes2>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x04, 0x05];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_222(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| {
                crate::decode::decode_type_222(
                    b,
                    bittensor_metadata::depth::Depth::ROOT,
                    &raw mut (*out).bytes,
                )
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hashed_accounts_falcon_account_profiles_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBytes4>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x06, 0x07, 0x08, 0x09];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_19(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| {
                crate::decode::decode_type_19(
                    b,
                    bittensor_metadata::depth::Depth::ROOT,
                    &raw mut (*out).bytes,
                )
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_hashed_accounts_off_curve_auto_register_decode(
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x01];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_pq_keys_max_pq_public_key_len_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xA0, 0x07, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_pq_keys_max_migration_proof_len_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x00, 0x04, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_pq_keys_max_migrations_per_block_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x04, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_pq_keys_migration_longevity_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_pq_keys_migration_priority_decode(
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0xE8, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_lending_pallet_id_decode(
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPalletId>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x62, 0x74, 0x2F, 0x6C, 0x65, 0x6E, 0x64, 0x73];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_591(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_591(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_constant_lending_max_positions_per_holder_decode(
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    static BYTES: &[u8] = &[0x00, 0x01, 0x00, 0x00];
    crate::support::status(unsafe {
        crate::support::decode_embedded(
            BYTES,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}
