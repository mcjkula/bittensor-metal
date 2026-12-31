//! Storage key encoders and value decoders.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_account_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xB9, 0x9D, 0x88, 0x0E, 0xC6, 0x81, 0x79, 0x9C, 0x0C, 0xF3, 0x0E, 0x88,
                0x86, 0x37, 0x1D, 0xA9,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_account_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_3(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_3(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_extrinsic_count_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xBD, 0xC0, 0xBD, 0x30, 0x3E, 0x98, 0x55, 0x81, 0x3A, 0xA8, 0xA3, 0x0D,
                0x4E, 0xFC, 0x51, 0x12,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_extrinsic_count_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_inherents_applied_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x15, 0x6A, 0xFE, 0x25, 0x32, 0x3C, 0x70, 0xE4, 0x3E, 0xB7, 0x22, 0xED,
                0x7C, 0x88, 0x62, 0x97,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_inherents_applied_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_block_weight_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x34, 0xAB, 0xF5, 0xCB, 0x34, 0xD6, 0x24, 0x43, 0x78, 0xCD, 0xDB, 0xF1,
                0x8E, 0x84, 0x9D, 0x96,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_block_weight_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerDispatchClassWeight>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_11(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_11(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_all_extrinsics_len_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xA8, 0x6D, 0xA5, 0xA9, 0x32, 0x68, 0x4F, 0x19, 0x95, 0x39, 0x83, 0x6F,
                0xCB, 0x8C, 0x88, 0x6F,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_all_extrinsics_len_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_block_hash_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xA4, 0x47, 0x04, 0xB5, 0x68, 0xD2, 0x16, 0x67, 0x35, 0x6A, 0x5A, 0x05,
                0x0C, 0x11, 0x87, 0x46,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_block_hash_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_14(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_14(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_extrinsic_data_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xDF, 0x1D, 0xAE, 0xB8, 0x98, 0x68, 0x37, 0xF2, 0x1C, 0xC5, 0xD1, 0x75,
                0x96, 0xBB, 0x78, 0xD1,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_extrinsic_data_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_15(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_15(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_number_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x02, 0xA5, 0xC1, 0xB1, 0x9A, 0xB7, 0xA0, 0x4F, 0x53, 0x6C, 0x51, 0x9A,
                0xCA, 0x49, 0x83, 0xAC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_number_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_parent_hash_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x8A, 0x42, 0xF3, 0x33, 0x23, 0xCB, 0x5C, 0xED, 0x3B, 0x44, 0xDD, 0x82,
                0x5F, 0xDA, 0x9F, 0xCC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_parent_hash_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_14(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_14(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_digest_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x99, 0xE7, 0xF9, 0x3F, 0xC6, 0xA9, 0x8F, 0x08, 0x74, 0xFD, 0x05, 0x7F,
                0x11, 0x1C, 0x4D, 0x2D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_digest_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDigestView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_16(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_16(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_events_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x80, 0xD4, 0x1E, 0x5E, 0x16, 0x05, 0x67, 0x65, 0xBC, 0x84, 0x61, 0x85,
                0x10, 0x72, 0xC9, 0xD7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_events_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEventRecordCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_20(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_20(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_event_count_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x0A, 0x98, 0xFD, 0xBE, 0x9C, 0xE6, 0xC5, 0x58, 0x37, 0x57, 0x6C, 0x60,
                0xC7, 0xAF, 0x38, 0x50,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_event_count_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_event_topics_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xBB, 0x94, 0xE1, 0xC2, 0x1A, 0xDA, 0xB7, 0x14, 0x98, 0x3C, 0xF0, 0x66,
                0x22, 0xE1, 0xDE, 0x76,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_event_topics_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32U32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_141(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_141(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_last_runtime_upgrade_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xF9, 0xCC, 0xE9, 0xC8, 0x88, 0x46, 0x9B, 0xB1, 0xA0, 0xDC, 0xEA, 0xA1,
                0x29, 0x67, 0x2E, 0xF8,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_last_runtime_upgrade_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLastRuntimeUpgradeInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_142(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_142(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_upgraded_to_u32_ref_count_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x56, 0x84, 0xA0, 0x22, 0xA3, 0x4D, 0xD8, 0xBF, 0xA2, 0xBA, 0xAF, 0x44,
                0xF1, 0x72, 0xB7, 0x10,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_upgraded_to_u32_ref_count_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_upgraded_to_triple_ref_count_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xA7, 0xFD, 0x6C, 0x28, 0x83, 0x6B, 0x9A, 0x28, 0x52, 0x2D, 0xC9, 0x24,
                0x11, 0x0C, 0xF4, 0x39,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_upgraded_to_triple_ref_count_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_execution_phase_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0xFF, 0x55, 0x3B, 0x5A, 0x98, 0x62, 0xA5, 0x16, 0x93, 0x9D, 0x82, 0xB3,
                0xD3, 0xD8, 0x66, 0x1A,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_execution_phase_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPhase>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_140(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_140(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_authorized_upgrade_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x2F, 0xA9, 0xF1, 0xBF, 0x25, 0x56, 0x78, 0x08, 0x77, 0x1B, 0xFF, 0x09,
                0x1D, 0xC8, 0x9E, 0xCD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_authorized_upgrade_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCodeUpgradeAuthorization>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_144(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_144(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_extrinsic_weight_reclaimed_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58,
                0xCE, 0xF7, 0x0C, 0xCF, 0x05, 0x57, 0x43, 0x73, 0x8B, 0x7A, 0x91, 0xA6, 0xFB, 0x88,
                0xEC, 0xE3, 0x3C, 0xAC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_system_extrinsic_weight_reclaimed_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorWeight>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_12(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_12(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_randomness_collective_flip_random_material_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xBD, 0x2A, 0x52, 0x93, 0x79, 0x47, 0x50, 0x88, 0xD3, 0xE2, 0x9A, 0x91, 0x8C, 0xD4,
                0x78, 0x72, 0x1A, 0x39, 0xEC, 0x76, 0x7B, 0xD5, 0x26, 0x91, 0x11, 0xE6, 0x49, 0x2A,
                0x16, 0x75, 0x70, 0x2A,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_randomness_collective_flip_random_material_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorH256Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_471(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_471(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_timestamp_now_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xF0, 0xC3, 0x65, 0xC3, 0xCF, 0x59, 0xD6, 0x71, 0xEB, 0x72, 0xDA, 0x0E, 0x7A, 0x41,
                0x13, 0xC4, 0x9F, 0x1F, 0x05, 0x15, 0xF4, 0x62, 0xCD, 0xCF, 0x84, 0xE0, 0xF1, 0xD6,
                0x04, 0x5D, 0xFC, 0xBB,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_timestamp_now_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_timestamp_did_update_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xF0, 0xC3, 0x65, 0xC3, 0xCF, 0x59, 0xD6, 0x71, 0xEB, 0x72, 0xDA, 0x0E, 0x7A, 0x41,
                0x13, 0xC4, 0xBB, 0xD1, 0x08, 0xC4, 0x89, 0x99, 0x64, 0xF7, 0x07, 0xFD, 0xAF, 0xFB,
                0x82, 0x63, 0x60, 0x65,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_timestamp_did_update_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_aura_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04,
                0x24, 0x38, 0x5E, 0x06, 0x21, 0xC4, 0x86, 0x9A, 0xA6, 0x0C, 0x02, 0xBE, 0x9A, 0xDC,
                0xC9, 0x8A, 0x0D, 0x1D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_aura_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPqAuthorityIdCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_352(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_352(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_aura_pending_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04,
                0x24, 0x38, 0x45, 0x47, 0xCB, 0x39, 0xD2, 0xB3, 0xB5, 0xA7, 0xB9, 0x42, 0x8B, 0x60,
                0xB5, 0x3E, 0xA1, 0x4C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_aura_pending_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleSlotPqAuthorityIdCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_472(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_472(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_aura_current_slot_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04,
                0x24, 0x38, 0x06, 0x15, 0x5B, 0x3C, 0xD9, 0xA8, 0xC9, 0xE5, 0xE9, 0xA2, 0x3F, 0xD5,
                0xDC, 0x13, 0xA5, 0xED,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_aura_current_slot_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSlot>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_state_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0xF3, 0x9A, 0x10, 0x7F, 0x2D, 0x8D, 0x38, 0x54, 0xC9, 0xAB, 0xA9, 0xB0,
                0x21, 0xF4, 0x3D, 0x9C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_state_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorStoredState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_473(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_473(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_pending_change_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0x2F, 0xF6, 0x59, 0x91, 0xB1, 0xC9, 0x15, 0xDD, 0x6C, 0xC8, 0xD4, 0x82,
                0x5E, 0xAC, 0xFC, 0xB4,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_pending_change_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorStoredPendingChange>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_474(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_474(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_next_forced_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0x01, 0xD7, 0x81, 0x81, 0x26, 0xBD, 0x9B, 0x30, 0x74, 0x80, 0x3E, 0x91,
                0xF4, 0xC9, 0x1B, 0x59,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_next_forced_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_stalled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0x7D, 0xDD, 0x01, 0x34, 0x61, 0xB7, 0x2C, 0x30, 0x04, 0xF9, 0xC0, 0xCA,
                0x3F, 0xAF, 0x9E, 0xBE,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_stalled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32U32>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_current_set_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0x8A, 0x2D, 0x09, 0x46, 0x3E, 0xFF, 0xCC, 0x78, 0xA2, 0x2D, 0x75, 0xB9,
                0xCB, 0x87, 0xDF, 0xFC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_current_set_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_set_id_session_encode(
    key: Option<core::ptr::NonNull<u64>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0xD4, 0x7C, 0xB8, 0xF5, 0x32, 0x8A, 0xF7, 0x43, 0xDD, 0xFB, 0x36, 0x1E,
                0x71, 0x80, 0xE7, 0xFC,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_7(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_set_id_session_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96,
                0x78, 0xDC, 0x5E, 0x06, 0x21, 0xC4, 0x86, 0x9A, 0xA6, 0x0C, 0x02, 0xBE, 0x9A, 0xDC,
                0xC9, 0x8A, 0x0D, 0x1D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_grandpa_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTuplePqAuthorityIdU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_475(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_475(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_total_issuance_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0x57, 0xC8, 0x75, 0xE4, 0xCF, 0xF7, 0x41, 0x48, 0xE4, 0x62, 0x8F, 0x26,
                0x4B, 0x97, 0x4C, 0x80,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_total_issuance_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_inactive_issuance_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0x1C, 0xCD, 0xE6, 0x87, 0x28, 0x81, 0xF8, 0x93, 0xA2, 0x1D, 0xE9, 0x3D,
                0xFE, 0x97, 0x0C, 0xD5,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_inactive_issuance_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_account_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0xB9, 0x9D, 0x88, 0x0E, 0xC6, 0x81, 0x79, 0x9C, 0x0C, 0xF3, 0x0E, 0x88,
                0x86, 0x37, 0x1D, 0xA9,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_account_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountData>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_5(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_5(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_locks_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0x21, 0x8F, 0x26, 0xC7, 0x3A, 0xDD, 0x63, 0x48, 0x97, 0x55, 0x0B, 0x40,
                0x03, 0xB2, 0x6B, 0xC6,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_locks_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBalanceLockCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_477(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_477(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_reserves_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0x60, 0xC9, 0xAB, 0x73, 0x84, 0xF3, 0x6F, 0x3D, 0xE7, 0x9A, 0x68, 0x5F,
                0xA2, 0x2B, 0x44, 0x91,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_reserves_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorReserveDataCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_481(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_481(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_holds_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0x81, 0x11, 0x87, 0xED, 0xE3, 0xC6, 0x1F, 0x32, 0x69, 0x34, 0x4D, 0x16,
                0x8D, 0x3E, 0x63, 0x37,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_holds_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorIdAmountRuntimeHoldReasonCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_484(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_484(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_freezes_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xC2, 0x26, 0x12, 0x76, 0xCC, 0x9D, 0x1F, 0x85, 0x98, 0xEA, 0x4B, 0x6A, 0x74, 0xB1,
                0x5C, 0x2F, 0xB1, 0xC0, 0xEB, 0x12, 0xE0, 0x38, 0xE5, 0xC7, 0xF9, 0x1E, 0x12, 0x0E,
                0xD4, 0xB7, 0xEB, 0xF1,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_balances_freezes_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorIdAmountRuntimeFreezeReasonCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_491(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_491(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_payment_next_fee_multiplier_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x3F, 0x14, 0x67, 0xA0, 0x96, 0xBC, 0xD7, 0x1A, 0x5B, 0x6A, 0x0C, 0x81, 0x55, 0xE2,
                0x08, 0x10, 0x3F, 0x2E, 0xDF, 0x3B, 0xDF, 0x38, 0x1D, 0xEB, 0xE3, 0x31, 0xAB, 0x74,
                0x46, 0xAD, 0xDF, 0xDC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_payment_next_fee_multiplier_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedPointFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_367(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_367(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_payment_storage_version_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x3F, 0x14, 0x67, 0xA0, 0x96, 0xBC, 0xD7, 0x1A, 0x5B, 0x6A, 0x0C, 0x81, 0x55, 0xE2,
                0x08, 0x10, 0x30, 0x8C, 0xE9, 0x61, 0x5D, 0xE0, 0x77, 0x5A, 0x82, 0xF8, 0xA9, 0x4D,
                0xC3, 0xD2, 0x85, 0xA1,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_payment_storage_version_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorReleases>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_496(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_496(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_activity_cutoff_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x35, 0xE5, 0xCF, 0x72, 0xD7, 0x60, 0x25, 0x61, 0x1C, 0x83, 0x0E, 0xF9,
                0xCC, 0xA0, 0xA6, 0xA0,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_activity_cutoff_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_freeze_window_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA3, 0x3F, 0x38, 0x6F, 0x70, 0xFB, 0x01, 0x9C, 0x63, 0x60, 0x5A, 0x60,
                0x7B, 0x69, 0x25, 0x32,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_freeze_window_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_hyperparam_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB0, 0xDE, 0x68, 0x01, 0x7B, 0xCC, 0xC1, 0x2A, 0xD7, 0xDC, 0x7C, 0x63,
                0x08, 0xF7, 0x46, 0xA7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_hyperparam_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_dissolve_network_schedule_duration_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAB, 0xCA, 0x7C, 0xAA, 0xA9, 0x71, 0x9F, 0x66, 0x25, 0xC9, 0x90, 0x79,
                0x4B, 0xBB, 0x96, 0x80,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_dissolve_network_schedule_duration_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_hotkey_swap_on_netuid_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLastHotkeySwapOnNetuidKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x44, 0x15, 0xBF, 0x51, 0xB9, 0x8C, 0x97, 0x5C, 0x83, 0x4A, 0xFE, 0x9F,
                0x5E, 0x33, 0xBD, 0x4F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_hotkey_swap_on_netuid_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_stake_move_cooldown_until_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeMoveCooldownUntilKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4B, 0x0E, 0xE9, 0x45, 0x23, 0x51, 0x9D, 0x75, 0xF0, 0xC2, 0xBE, 0x1D,
                0x93, 0xD2, 0x0A, 0x2C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_stake_move_cooldown_until_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_successor_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorHotkeySuccessorKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE8, 0x36, 0xA8, 0x29, 0x0E, 0x0F, 0x6B, 0x64, 0x4D, 0x4A, 0x9F, 0x0E,
                0x51, 0x5E, 0x04, 0xA3,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_successor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_root_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorHotkeyRootKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF1, 0x5D, 0x33, 0x3A, 0xD1, 0x4F, 0x3D, 0x67, 0xAB, 0xDC, 0xFC, 0xBC,
                0x6D, 0x66, 0x42, 0xBF,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_root_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_successor_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFB, 0x72, 0x27, 0x3C, 0xA2, 0xA9, 0x3F, 0xCE, 0x7F, 0xD6, 0x22, 0xCC,
                0x2E, 0x00, 0xBE, 0x57,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_successor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_root_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x76, 0xD1, 0x58, 0x03, 0xB5, 0x0C, 0xDE, 0x6F, 0x73, 0x7A, 0xA6, 0x4A,
                0xEF, 0x40, 0xDB, 0xAF,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_root_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_next_stake_job_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD8, 0x4F, 0xA6, 0x1F, 0x49, 0x9C, 0x17, 0x07, 0xC4, 0x7F, 0x78, 0x69,
                0xDD, 0x7E, 0xE3, 0x4E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_next_stake_job_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_weight_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x6B, 0x26, 0x84, 0x76, 0x2C, 0x3B, 0x1E, 0x22, 0xFF, 0xB4, 0xA9, 0x29,
                0x39, 0x29, 0x87, 0x41,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_weight_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ck_burn_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x15, 0x81, 0xE6, 0xF1, 0xD9, 0xB1, 0x62, 0xDD, 0x3E, 0x2B, 0x0F, 0x2F,
                0xEE, 0x9C, 0x6B, 0xD0,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ck_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_delegate_take_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD0, 0x05, 0x4F, 0x7A, 0xB1, 0x83, 0x1B, 0x95, 0x7E, 0x98, 0x88, 0xAC,
                0x9C, 0x21, 0xF1, 0xE3,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_delegate_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_delegate_take_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE7, 0x03, 0xF0, 0x54, 0xB9, 0x3B, 0x8E, 0x22, 0x26, 0x43, 0x75, 0x66,
                0xD5, 0x54, 0x72, 0xDD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_delegate_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_childkey_take_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDB, 0xA0, 0x18, 0x85, 0x9C, 0xAB, 0x7E, 0x98, 0x9F, 0x77, 0x66, 0x94,
                0x57, 0xB3, 0x94, 0xBE,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_childkey_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_childkey_take_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF1, 0x4F, 0x14, 0xD9, 0x03, 0xE9, 0x99, 0x40, 0x45, 0xFF, 0x19, 0x02,
                0xB3, 0xE5, 0x13, 0xDC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_childkey_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_childkey_take_per_subnet_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x26, 0x93, 0x80, 0x41, 0x46, 0x0B, 0xAC, 0x9F, 0xCF, 0xAA, 0xC5, 0x96,
                0xD6, 0x4B, 0x79, 0x17,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_childkey_take_per_subnet_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xEC, 0xA6, 0xB7, 0xA1, 0xFD, 0xC9, 0xF6, 0x89, 0x18, 0x4E, 0xCB, 0x4F,
                0x35, 0x9C, 0x05, 0x18,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_account_flags_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCB, 0xC1, 0x9C, 0x3A, 0x72, 0x7D, 0x2E, 0xCD, 0xD4, 0xD9, 0x5E, 0xC0,
                0xEC, 0x17, 0xF2, 0xD9,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_account_flags_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::U128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_9(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_9(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_swap_basket_credits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorHotkeySwapBasketCreditsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE0, 0xC1, 0xA4, 0x7A, 0x78, 0x2F, 0x2F, 0x1E, 0x38, 0xEC, 0xA2, 0x6E,
                0xB3, 0xEF, 0x33, 0xF6,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_swap_basket_credits_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_delegates_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x60, 0xD1, 0xF0, 0xFF, 0x64, 0x8E, 0x4C, 0x86, 0xEA, 0x41, 0x3F, 0xC0,
                0x17, 0x3D, 0x40, 0x38,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_delegates_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_childkey_take_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorChildkeyTakeKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD0, 0x4E, 0xC7, 0x97, 0x4E, 0xA9, 0xDD, 0x69, 0xDF, 0x49, 0x20, 0xA9,
                0x1B, 0x70, 0x94, 0x43,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_childkey_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_47(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_47(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_childkey_threshold_checks_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x86, 0x6C, 0x5F, 0x80, 0x7F, 0xCD, 0x86, 0xC3, 0xCB, 0xB6, 0x17, 0xDD,
                0xE7, 0x15, 0x57, 0x0B,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_childkey_threshold_checks_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_childkey_threshold_suspended_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x91, 0x59, 0xA6, 0x3F, 0xB1, 0x59, 0x2B, 0x18, 0x4A, 0x9A, 0x02, 0x34,
                0x84, 0x71, 0xE5, 0x9D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_childkey_threshold_suspended_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_child_keys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorPendingChildKeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAE, 0x80, 0x49, 0xEA, 0x93, 0xE8, 0x00, 0x20, 0xB8, 0x1E, 0xDB, 0xB0,
                0x05, 0x4E, 0xD1, 0x41,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_child_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleTupleU64AccountId32CursorU64>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_500(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_500(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_child_keys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorChildKeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4B, 0xF3, 0x00, 0x57, 0xB0, 0xF6, 0x42, 0x19, 0x55, 0x6B, 0x6C, 0xC1,
                0x5B, 0xD2, 0x80, 0x4A,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_child_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64AccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_50(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_50(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_parent_keys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorParentKeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDE, 0x41, 0xAE, 0x13, 0xAE, 0x40, 0xA9, 0xD3, 0xC5, 0xFD, 0x9B, 0x3B,
                0xDE, 0xA8, 0x6F, 0xE2,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_parent_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64AccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_50(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_50(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_dividends_per_subnet_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaDividendsPerSubnetKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x36, 0x2D, 0x40, 0x1E, 0xA7, 0xC9, 0x39, 0x84, 0xE8, 0x97, 0x63, 0xDA,
                0xCA, 0x2C, 0xBF, 0x3B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_dividends_per_subnet_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_alpha_dividends_per_subnet_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorRootAlphaDividendsPerSubnetKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB4, 0x5A, 0xAC, 0x03, 0x35, 0x23, 0x31, 0x18, 0x90, 0x26, 0xAA, 0xB7,
                0x61, 0xBD, 0xAB, 0x0F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_alpha_dividends_per_subnet_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_basket_deposits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorPendingBasketDepositsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x54, 0x39, 0xB7, 0xDF, 0xFA, 0xC0, 0x06, 0x49, 0x42, 0x58, 0xEA, 0x5A,
                0xE2, 0x9F, 0x4B, 0xBB,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_basket_deposits_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_basket_flush_cursor_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBF, 0x68, 0xE2, 0x74, 0x13, 0xEE, 0xD9, 0xD2, 0xEE, 0x39, 0x73, 0xC7,
                0x9C, 0xA3, 0x79, 0x0E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_basket_flush_cursor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_15(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_15(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_rates_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorDeferredBasketRatesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x77, 0xBB, 0x8F, 0x56, 0xE5, 0xBF, 0x58, 0xE4, 0x58, 0x0B, 0xFD, 0x9E,
                0xED, 0xA4, 0x21, 0x6D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_rates_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDeferredBasketState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_501(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_501(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_generation_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x68, 0xD9, 0xA1, 0x9C, 0x64, 0x57, 0xEF, 0xE5, 0x88, 0x03, 0x84, 0x71,
                0xA4, 0xC5, 0x84, 0x02,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_generation_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_debts_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorDeferredBasketDebtsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x37, 0xDA, 0x55, 0xAA, 0x45, 0x76, 0x02, 0x83, 0x3B, 0x17, 0x7A, 0x08,
                0xE0, 0x82, 0x3C, 0x1F,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_debts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidDeferredBasketDebtCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_502(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_502(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_conversions_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorDeferredBasketConversionsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAC, 0xD4, 0x0F, 0x63, 0xA2, 0xCC, 0x6D, 0xDC, 0x64, 0x31, 0x00, 0x73,
                0xC8, 0xC8, 0xFD, 0xF8,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_7(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_conversions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDeferredBasketConversion>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_508(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_508(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_cash_rate_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2A, 0x02, 0x04, 0x53, 0x3B, 0x20, 0x0A, 0x36, 0x96, 0x3D, 0x95, 0x0C,
                0xD1, 0x1B, 0x7F, 0x0D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_cash_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_358(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_358(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_cash_claimed_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorDeferredBasketCashClaimedKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x46, 0x7C, 0x65, 0x68, 0x42, 0x05, 0x36, 0x9C, 0xC1, 0x75, 0x76, 0x69,
                0x01, 0xF2, 0x79, 0x50,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_cash_claimed_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::I128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_356(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_356(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_cash_reserve_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDA, 0xC4, 0xC6, 0xC5, 0x51, 0x63, 0xBC, 0xE7, 0x4C, 0xF1, 0x1B, 0x97,
                0xEC, 0xAB, 0x0B, 0x9D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_deferred_basket_cash_reserve_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_block_emission_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x34, 0xEB, 0xDB, 0x22, 0xBB, 0xD0, 0x4C, 0x61, 0xEF, 0x98, 0xF1, 0x97,
                0x49, 0x07, 0xC6, 0x8D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_block_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_hotkey_emission_on_netuid_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLastHotkeyEmissionOnNetuidKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF7, 0xF0, 0xD4, 0x27, 0x6F, 0x43, 0xCE, 0x49, 0xC3, 0xA2, 0x61, 0xEA,
                0xDC, 0x2A, 0xC4, 0x6A,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_hotkey_emission_on_netuid_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA3, 0x36, 0xE3, 0x9C, 0x40, 0x86, 0xC4, 0xD5, 0xF4, 0x3B, 0x7E, 0x6D,
                0xFF, 0x8A, 0x04, 0xF6,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_issuance_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x57, 0xC8, 0x75, 0xE4, 0xCF, 0xF7, 0x41, 0x48, 0xE4, 0x62, 0x8F, 0x26,
                0x4B, 0x97, 0x4C, 0x80,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_issuance_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_removal_mode_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC8, 0x5F, 0xDC, 0xB5, 0xBC, 0xA6, 0x25, 0xDC, 0xBF, 0xBC, 0x46, 0x18,
                0xB5, 0x0F, 0xD8, 0xCD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_removal_mode_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoRemovalMode>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_total_tao_burned_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4C, 0x64, 0x01, 0x8B, 0xA8, 0x47, 0x52, 0x48, 0xD0, 0xE1, 0x2A, 0x4C,
                0x69, 0xD8, 0x9B, 0xAC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_tao_burned_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_tao_recycled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5E, 0xBE, 0xD7, 0x71, 0xC1, 0xB5, 0xAA, 0x71, 0x18, 0x78, 0x5D, 0x81,
                0x2B, 0x01, 0x8B, 0x98,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_tao_recycled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_burned_last_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x26, 0x91, 0xB8, 0xE1, 0xBF, 0x51, 0xBE, 0x46, 0xF2, 0xD5, 0x23, 0xE6,
                0x70, 0xD5, 0xEC, 0x1C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_burned_last_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_recycled_last_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE1, 0x50, 0xF8, 0x3C, 0x64, 0x1B, 0x0A, 0x98, 0x01, 0x7A, 0x2D, 0xD1,
                0x12, 0x2D, 0x5A, 0xB9,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_recycled_last_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_burned_this_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE2, 0x4C, 0xEB, 0x48, 0x63, 0xC6, 0x13, 0xCE, 0x8F, 0x3A, 0x84, 0x52,
                0xE5, 0x2B, 0x10, 0x29,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_burned_this_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_recycled_this_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x99, 0x4E, 0x5F, 0x6F, 0xA5, 0xE9, 0x56, 0xC7, 0x4E, 0x48, 0xE4, 0x2D,
                0xAB, 0xA3, 0x68, 0x23,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_recycled_this_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_issuance_accounting_gap_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC4, 0xE9, 0x32, 0x51, 0x0D, 0xAF, 0x77, 0x6C, 0x59, 0xB3, 0x1D, 0xAC,
                0x10, 0x2C, 0xD9, 0xB7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_issuance_accounting_gap_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::I128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_356(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_356(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_stake_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4F, 0x85, 0xA3, 0x60, 0x32, 0x59, 0x38, 0x4A, 0x5F, 0xA5, 0x49, 0x4B,
                0x7D, 0x7F, 0xDB, 0x8C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_stake_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_moving_alpha_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x65, 0xEF, 0x4B, 0x63, 0x11, 0x93, 0x37, 0x43, 0xA0, 0x27, 0xC3, 0x60,
                0x2F, 0xBA, 0xBE, 0x20,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_moving_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_355(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_355(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_moving_price_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1A, 0xBF, 0x1B, 0x0F, 0x4F, 0xD1, 0x4F, 0x7B, 0x72, 0xEE, 0x50, 0xF9,
                0xD9, 0x1D, 0x59, 0x15,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_moving_price_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_355(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_355(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_fast_moving_price_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x03, 0x5B, 0xA7, 0x4A, 0xFD, 0x47, 0x48, 0xC0, 0xF8, 0x21, 0xED, 0x38,
                0xEC, 0xF5, 0x24, 0x36,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_fast_moving_price_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_prop_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x01, 0x0C, 0xF3, 0xB5, 0x50, 0xF9, 0x33, 0x21, 0x1B, 0xEC, 0xCF, 0x08,
                0xE0, 0x04, 0x33, 0xE4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_prop_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_509(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_509(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_volume_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x3C, 0x32, 0x26, 0xE1, 0x41, 0x69, 0x60, 0x00, 0xB4, 0xB2, 0x39, 0xC6,
                0x5B, 0xC2, 0xB2, 0xB4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_volume_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::U128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_9(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_9(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_tao_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7A, 0x57, 0xDC, 0xE0, 0x16, 0x21, 0x15, 0x12, 0xD1, 0x70, 0x05, 0x61,
                0x06, 0x6B, 0x85, 0xA3,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_in_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x19, 0x05, 0xDF, 0x3B, 0x25, 0x16, 0xA1, 0x66, 0xB6, 0xF9, 0xFB, 0xA5,
                0x4F, 0xEF, 0x1C, 0xD8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_in_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_emission_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC9, 0x7B, 0xB5, 0xC5, 0x63, 0x1E, 0x5F, 0x59, 0x3B, 0x5B, 0xD2, 0xDA,
                0x84, 0xA5, 0xFA, 0x16,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_emission_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_out_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x25, 0x25, 0x7F, 0xBC, 0x54, 0x58, 0x41, 0x9B, 0x7B, 0xC7, 0xE8, 0xC4,
                0x4C, 0x52, 0x15, 0x21,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_out_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_tao_in_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDD, 0x62, 0xAE, 0x72, 0x37, 0x58, 0x1E, 0x8F, 0x6A, 0x68, 0x4F, 0x1E,
                0xCA, 0xE0, 0x62, 0x15,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_tao_in_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_excess_tao_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x85, 0x7B, 0x0A, 0x5B, 0x92, 0x0B, 0xC5, 0xE4, 0x1C, 0xB0, 0x69, 0x5A,
                0x4B, 0x7D, 0x38, 0xE7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_excess_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_cumulative_tao_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF3, 0x5C, 0xA6, 0x6F, 0x87, 0xF3, 0xB0, 0x61, 0x11, 0x28, 0xE0, 0x8C,
                0xDE, 0xE7, 0x8E, 0x7F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_cumulative_tao_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_basket_sell_rate_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x49, 0xFB, 0xAF, 0xFA, 0xF2, 0xD7, 0x8E, 0x2D, 0x4A, 0x50, 0x01, 0xE8,
                0x6F, 0x30, 0xA2, 0x94,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_basket_sell_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_basket_live_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAB, 0xE2, 0x3B, 0xBF, 0xAC, 0xA2, 0xA2, 0xD8, 0x82, 0x84, 0x18, 0x8F,
                0xB2, 0xAF, 0xFB, 0x46,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_basket_live_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_sell_allowance_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketSellAllowanceKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCB, 0x94, 0x9E, 0xC3, 0x2C, 0xA7, 0xDC, 0xFE, 0xA9, 0x38, 0x1C, 0x7B,
                0x62, 0x90, 0xEA, 0x25,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_sell_allowance_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_live_alpha_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketLiveAlphaKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCF, 0xD0, 0x43, 0xEC, 0x9D, 0x0E, 0xA2, 0xEE, 0xB1, 0x70, 0x13, 0x09,
                0x90, 0xBA, 0xF2, 0xB6,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_live_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_sell_rate_last_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketSellRateLastKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDE, 0x12, 0x36, 0x7A, 0x9E, 0xFD, 0xC5, 0x66, 0x02, 0x0A, 0xDF, 0x6C,
                0xF8, 0xC7, 0xAD, 0x39,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_sell_rate_last_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_root_sell_tao_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x55, 0x11, 0xFA, 0x6D, 0x2C, 0x75, 0xAD, 0x40, 0x00, 0xFC, 0x94, 0x5B,
                0x59, 0x74, 0xB6, 0xFB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_root_sell_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_in_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2C, 0xE1, 0x2F, 0x70, 0x07, 0x57, 0x46, 0x47, 0xD6, 0x92, 0xAC, 0x7E,
                0xDF, 0x8B, 0x7A, 0x53,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_in_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_out_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x78, 0x37, 0x97, 0x8C, 0xC6, 0x74, 0x61, 0x12, 0xA2, 0xC9, 0xE6, 0x80,
                0xA1, 0x8C, 0xFC, 0xB9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_alpha_out_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_protocol_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFF, 0x7E, 0xBE, 0x49, 0xC2, 0x92, 0x7C, 0x36, 0x7A, 0x84, 0xC8, 0xFD,
                0x80, 0xBB, 0xCE, 0x7D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_protocol_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staking_hotkeys_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB7, 0xD3, 0x2A, 0x04, 0x08, 0xAB, 0x25, 0xB3, 0x0D, 0xAC, 0x6E, 0xC2,
                0xCB, 0x66, 0xFE, 0x1F,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staking_hotkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_183(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_183(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owned_hotkeys_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x88, 0x2F, 0x0D, 0x11, 0xAF, 0xA2, 0x7A, 0x40, 0x91, 0x8E, 0x90, 0xF0,
                0x95, 0x80, 0x01, 0x25,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owned_hotkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_183(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_183(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_auto_stake_destination_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAutoStakeDestinationKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x81, 0x5B, 0x42, 0x32, 0xD8, 0x51, 0xE2, 0xF5, 0x76, 0x6B, 0x50, 0xC6,
                0x04, 0x14, 0x46, 0x96,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_auto_stake_destination_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_auto_stake_destination_coldkeys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAutoStakeDestinationColdkeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF3, 0xBD, 0x0C, 0x91, 0xDA, 0x5A, 0x81, 0xD4, 0x25, 0x83, 0xD8, 0x70,
                0x5F, 0x86, 0x93, 0x49,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_auto_stake_destination_coldkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_183(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_183(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_announcement_delay_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA1, 0xE9, 0x4C, 0xF4, 0x9B, 0x8D, 0x02, 0xB2, 0xBB, 0x67, 0x4B, 0x40,
                0x7E, 0x7A, 0x38, 0x32,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_announcement_delay_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_reannouncement_delay_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x61, 0xB2, 0x9E, 0x17, 0xE0, 0xBC, 0xDE, 0xE3, 0x2F, 0xDA, 0x84, 0x45,
                0x7C, 0xBB, 0x3F, 0xBF,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_reannouncement_delay_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_announcements_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x22, 0x72, 0x8D, 0x43, 0x7B, 0x9D, 0x3B, 0x8C, 0x63, 0xD9, 0x94, 0xDE,
                0x95, 0x5B, 0x15, 0xAF,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_announcements_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32H256>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_510(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_510(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_destination_reservations_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x42, 0xA7, 0xB9, 0x20, 0x87, 0x7A, 0x21, 0x0B, 0x66, 0xFE, 0x63, 0x1E,
                0x3D, 0x69, 0xCA, 0xB8,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_destination_reservations_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_reserved_destination_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA1, 0x50, 0x53, 0x4E, 0x3C, 0x6D, 0xFF, 0x47, 0xB8, 0xD8, 0x66, 0x52,
                0xE3, 0x3C, 0x50, 0x3F,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_reserved_destination_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_disputes_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x76, 0x18, 0x6C, 0xFB, 0x30, 0x64, 0xF0, 0x64, 0x80, 0xE4, 0xA4, 0x80,
                0x60, 0x03, 0x2C, 0x0C,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_disputes_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_allowed_from_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x8B, 0x09, 0x95, 0xE3, 0xD7, 0x90, 0x9D, 0xFA, 0xC7, 0xEC, 0x66, 0xF6,
                0x5F, 0x9F, 0x75, 0x8C,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_allowed_from_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_hotkey_alpha_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTotalHotkeyAlphaKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xEE, 0x25, 0xC3, 0xB5, 0xB1, 0x88, 0x68, 0x63, 0x48, 0x04, 0x97, 0x90,
                0x7F, 0x18, 0x29, 0xE6,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_hotkey_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_alpha_staked_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4F, 0x7D, 0x08, 0x14, 0x27, 0x02, 0x46, 0xA6, 0x48, 0xA7, 0x71, 0x4C,
                0x1E, 0x45, 0xCF, 0xA8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_alpha_staked_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_hotkey_alpha_last_epoch_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTotalHotkeyAlphaLastEpochKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x87, 0x68, 0xB6, 0xBD, 0x91, 0x89, 0x31, 0x35, 0x26, 0x65, 0x3F, 0xE8,
                0xD3, 0xA2, 0x15, 0x59,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_hotkey_alpha_last_epoch_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_hotkey_shares_v2_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTotalHotkeySharesV2Key>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE4, 0x7C, 0x63, 0x7A, 0xA8, 0x2C, 0x21, 0x53, 0x7E, 0xB9, 0xCA, 0xA5,
                0x11, 0xE5, 0x43, 0xC5,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_hotkey_shares_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeFloat>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_511(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_511(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_v2_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaV2Key>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x42, 0x1D, 0x81, 0x74, 0x60, 0x3A, 0x6A, 0x60, 0x36, 0x51, 0x1A, 0x76,
                0x19, 0xB4, 0x02, 0xF0,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeFloat>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_511(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_511(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_share_pool_epoch_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaSharePoolEpochKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD8, 0x51, 0x55, 0x2C, 0xD3, 0x5F, 0x25, 0xE6, 0xF6, 0x2C, 0x16, 0x8D,
                0xB3, 0xAA, 0x28, 0x38,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_share_pool_epoch_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_share_epoch_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaShareEpochKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7D, 0x5F, 0x64, 0x6B, 0x65, 0x04, 0xD6, 0xB1, 0x13, 0x79, 0x19, 0x74,
                0xDF, 0x34, 0x26, 0x04,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_share_epoch_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lock_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFB, 0x1E, 0xF9, 0x44, 0x55, 0xCC, 0x6B, 0x5A, 0x38, 0x40, 0x20, 0x67,
                0x54, 0x68, 0x6D, 0x98,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lock_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLockState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_514(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_514(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_locking_coldkeys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLockingColdkeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC3, 0x59, 0xE7, 0xA1, 0x37, 0x50, 0x78, 0xD1, 0x9A, 0x3A, 0xAB, 0xFD,
                0x7E, 0x2B, 0x4A, 0x33,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_locking_coldkeys_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_lock_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorHotkeyLockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x3F, 0x71, 0x11, 0x27, 0x2C, 0x6A, 0x61, 0xCF, 0x02, 0xC4, 0xFA, 0x8C,
                0x89, 0xB7, 0xAB, 0x0E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_lock_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLockState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_514(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_514(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_decaying_hotkey_lock_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorDecayingHotkeyLockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4E, 0xF0, 0x63, 0xAA, 0x96, 0x86, 0x2F, 0xF6, 0x29, 0x40, 0xBD, 0x14,
                0xDB, 0x31, 0x06, 0xE9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_decaying_hotkey_lock_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLockState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_514(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_514(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_decaying_lock_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorDecayingLockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x30, 0x78, 0xD8, 0x5E, 0xEC, 0x64, 0xD4, 0x16, 0x9D, 0x22, 0x3E, 0x89,
                0x6B, 0xF2, 0xE9, 0xE7,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_decaying_lock_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_cut_auto_lock_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x88, 0x56, 0xBE, 0xDC, 0x66, 0xAB, 0x9C, 0x3A, 0xE4, 0x26, 0xE5, 0xB6,
                0xB5, 0x2C, 0x8A, 0x1B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_cut_auto_lock_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_maturity_rate_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFE, 0xE4, 0xFE, 0xDB, 0xA0, 0x75, 0xF0, 0xCD, 0x6D, 0xAE, 0xA1, 0x64,
                0x18, 0x1E, 0xD3, 0xCB,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_maturity_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_unlock_rate_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4C, 0x75, 0x8F, 0x6A, 0x2B, 0xE5, 0xBE, 0xF8, 0x62, 0xDF, 0x91, 0x8D,
                0xB3, 0xE8, 0xCA, 0xDB,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_unlock_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_v2_map_last_key_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x6D, 0x89, 0x24, 0xB2, 0x74, 0x3A, 0xCC, 0x37, 0x06, 0xD5, 0x9B, 0x9E,
                0x10, 0x6A, 0x12, 0x2A,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_v2_map_last_key_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptBytes>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_516(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_516(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_token_symbol_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1D, 0x2B, 0x15, 0x76, 0xE3, 0x8A, 0x35, 0xD8, 0x56, 0x2C, 0xBC, 0xDF,
                0xC8, 0xDB, 0x12, 0x77,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_token_symbol_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_15(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_15(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_tao_flow_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x22, 0xC7, 0x15, 0x8F, 0x6B, 0x27, 0x46, 0xF4, 0x08, 0x5B, 0x89, 0x20,
                0x57, 0x03, 0x62, 0x58,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_tao_flow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<i64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_412(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_412(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_ema_tao_flow_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x9F, 0x25, 0xBD, 0x6B, 0x25, 0x73, 0x10, 0xB7, 0x2A, 0x93, 0x10, 0x52,
                0x0B, 0x27, 0xA6, 0x26,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_ema_tao_flow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64FixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_517(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_517(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_net_tao_flow_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC7, 0x06, 0xFD, 0xCB, 0xD8, 0x12, 0x1F, 0xD8, 0x99, 0x33, 0xFC, 0xD6,
                0x2E, 0x0C, 0x6D, 0x89,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_net_tao_flow_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_protocol_flow_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF7, 0x7B, 0x33, 0x57, 0x75, 0x00, 0x1E, 0xC7, 0x60, 0x86, 0xC5, 0xE4,
                0x54, 0xDB, 0xF1, 0x0E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_protocol_flow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<i64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_412(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_412(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_ema_protocol_flow_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x8E, 0x79, 0xEA, 0x44, 0xAF, 0x45, 0x12, 0x5E, 0xF2, 0x32, 0xA2, 0xE2,
                0x98, 0xB8, 0x06, 0xDD,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_ema_protocol_flow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64FixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_517(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_517(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_flow_cutoff_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7A, 0xFF, 0xF8, 0x6A, 0x9F, 0x45, 0x06, 0x6D, 0xE6, 0xC2, 0xBB, 0x63,
                0x2B, 0xF9, 0x6C, 0x0C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_flow_cutoff_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_358(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_358(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_norm_exponent_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7E, 0x29, 0xA7, 0x80, 0x3A, 0xCE, 0x49, 0x6E, 0x1A, 0x22, 0x26, 0xBD,
                0x3C, 0x77, 0xFE, 0xBB,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_norm_exponent_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_bar_quantile_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA7, 0x72, 0x00, 0x7D, 0xDE, 0x2E, 0xD6, 0x3E, 0x0F, 0x21, 0xB5, 0xF9,
                0xD7, 0xF1, 0x66, 0x50,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_bar_quantile_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_bar_rank_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD3, 0x3B, 0xD6, 0x86, 0x29, 0x0D, 0x01, 0x44, 0x75, 0x51, 0x34, 0x43,
                0x30, 0x58, 0x82, 0xBE,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_bar_rank_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_gate_exponent_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x88, 0xC7, 0x0E, 0x8D, 0xD0, 0xCF, 0x4A, 0xF3, 0xAE, 0xB9, 0x77, 0xBA,
                0x2E, 0xEE, 0x1D, 0xF4,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_gate_exponent_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_gate_bar_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7C, 0x9B, 0x0D, 0x29, 0x64, 0xCC, 0x73, 0xE7, 0x51, 0x96, 0x76, 0xC3,
                0xCC, 0x4D, 0x5D, 0xF9,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_gate_bar_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_start_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x06, 0x08, 0x3F, 0x8A, 0x71, 0x7E, 0xA8, 0x7D, 0x80, 0xC6, 0x4E, 0xB6,
                0xC2, 0xEA, 0x73, 0x9E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_start_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_gate_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x14, 0x9F, 0x01, 0xA5, 0x69, 0xCC, 0x48, 0x73, 0xA0, 0x76, 0x1E, 0x0C,
                0x87, 0x9A, 0x66, 0x81,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_gate_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_decay_rate_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x75, 0xB3, 0xE3, 0x4F, 0x25, 0x13, 0xDD, 0x06, 0x21, 0x91, 0x32, 0xE4,
                0xF8, 0xE8, 0x84, 0x03,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_decay_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_decay_checkpoint_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD2, 0xF6, 0xF7, 0xB1, 0x8A, 0x8A, 0x7B, 0x15, 0x98, 0x6F, 0x31, 0xA7,
                0x92, 0xA5, 0xC4, 0xAF,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_decay_checkpoint_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64SubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_518(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_518(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_maturity_checkpoint_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAD, 0x2F, 0xCE, 0x1B, 0x43, 0xB4, 0xC0, 0x98, 0xC6, 0x1E, 0x74, 0x94,
                0xAC, 0x17, 0x72, 0x10,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_maturity_checkpoint_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64SubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_518(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_518(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_gate_temperature_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x6F, 0x00, 0x20, 0xED, 0xB3, 0xC7, 0xBE, 0x82, 0x67, 0x0E, 0x78, 0x22,
                0x1B, 0x4B, 0x72, 0xCA,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_gate_temperature_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_price_gate_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB4, 0x35, 0x3B, 0xD5, 0x45, 0x63, 0x14, 0xC5, 0xED, 0x1D, 0x77, 0x48,
                0xB0, 0x84, 0xF5, 0x3B,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_price_gate_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_price_maturity_lambda_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x9B, 0x24, 0xBB, 0x18, 0x70, 0x7A, 0x6B, 0xD0, 0x91, 0xCF, 0x9D, 0xF2,
                0x9F, 0x23, 0x61, 0xF2,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_price_maturity_lambda_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_price_liquidity_k_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x41, 0x7C, 0xA3, 0x76, 0x77, 0x9E, 0x00, 0x5E, 0xD1, 0xFE, 0x61, 0x60,
                0x26, 0x53, 0x8F, 0x5A,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_price_liquidity_k_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_initial_funding_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0C, 0xC6, 0x15, 0x92, 0xDD, 0x08, 0x7B, 0x34, 0xE2, 0x38, 0x26, 0xBA,
                0x5F, 0xDA, 0x6D, 0x3D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_initial_funding_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorTupleU64TupleSubstrateFixedU128SubstrateFixedU128,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_519(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_519(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_maturity_rate_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x87, 0xFE, 0x0F, 0xD0, 0xBA, 0xB9, 0x57, 0x88, 0x8E, 0x8E, 0x9A, 0xB8,
                0x31, 0xC9, 0xE4, 0x82,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_maturity_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_cover_cap_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC3, 0x0A, 0x7C, 0x88, 0xBA, 0xC6, 0xB3, 0x3B, 0xB4, 0x57, 0x40, 0xF4,
                0xFB, 0x86, 0xF8, 0x60,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_cover_cap_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_short_min_hold_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x39, 0xE4, 0x1D, 0xBF, 0xAA, 0xB1, 0x80, 0xE7, 0x31, 0x41, 0x64, 0xC9,
                0xD6, 0x08, 0xAC, 0x00,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_short_min_hold_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_pending_cover_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1D, 0xAC, 0xF4, 0xCC, 0xD4, 0x51, 0x82, 0x1F, 0xAB, 0xE9, 0x01, 0x74,
                0xA2, 0x96, 0xB0, 0x71,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_pending_cover_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_burn_bonus_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD6, 0x72, 0xCA, 0xC0, 0x1E, 0x36, 0xFB, 0xC6, 0x75, 0xC9, 0xEB, 0x5A,
                0x5D, 0x76, 0x8B, 0x80,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_burn_bonus_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_lock_bonus_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD2, 0x92, 0x58, 0x3E, 0x14, 0x9B, 0xE3, 0x5A, 0xE1, 0x57, 0xD5, 0x57,
                0x1C, 0x51, 0x3F, 0x8F,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_lock_bonus_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_net_last_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x50, 0xFA, 0xB6, 0xEA, 0x1F, 0x6E, 0x3C, 0x25, 0x1A, 0xCA, 0x4B, 0x64,
                0xFB, 0xD0, 0xC9, 0x1D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_net_last_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_net_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFD, 0xE9, 0x31, 0x93, 0x2C, 0x0A, 0x36, 0x75, 0xE0, 0x2E, 0xF7, 0x44,
                0x9E, 0x9C, 0x87, 0xAC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_net_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::I128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_356(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_356(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_unmatured_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0C, 0x54, 0x92, 0x28, 0xAF, 0xBB, 0x63, 0x2B, 0xD7, 0x54, 0x01, 0x65,
                0x6F, 0x28, 0xEE, 0x94,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_unmatured_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorUnmatured>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_521(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_521(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_ema_smoothing_factor_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x37, 0x33, 0x54, 0xFA, 0x23, 0xFC, 0xA6, 0x80, 0xF5, 0xB9, 0xE5, 0x9C,
                0xBC, 0x7A, 0x51, 0x27,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_flow_ema_smoothing_factor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_used_work_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA9, 0x97, 0x92, 0x92, 0x4B, 0x6D, 0xE2, 0xAF, 0x25, 0x61, 0xEA, 0xB2,
                0xE1, 0xFD, 0xB2, 0xD9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_15(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_used_work_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_registrations_per_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5C, 0x42, 0xF4, 0x5D, 0xF5, 0xBE, 0xE1, 0x57, 0x84, 0x58, 0x2E, 0x48,
                0x9B, 0xD4, 0x53, 0xC9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_registrations_per_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_networks_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5F, 0x3B, 0xB7, 0xBC, 0xD0, 0xA0, 0x76, 0xA4, 0x8A, 0xBF, 0x8C, 0x25,
                0x6D, 0x22, 0x17, 0x21,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_networks_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_immunity_period_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBE, 0x4B, 0xEA, 0x26, 0x1C, 0xFE, 0x8A, 0x2B, 0x91, 0x1E, 0x68, 0x9C,
                0x94, 0x3B, 0xBD, 0x43,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_immunity_period_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_start_call_delay_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x73, 0x7F, 0xAA, 0xEB, 0x5D, 0xE5, 0x80, 0x64, 0x8B, 0xCD, 0x7D, 0x39,
                0x7E, 0x2B, 0x8C, 0x3D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_start_call_delay_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_min_lock_cost_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAF, 0x43, 0x19, 0xA2, 0x0E, 0xD5, 0x8E, 0xD2, 0xC5, 0x49, 0xE6, 0xB6,
                0xEA, 0x25, 0xFE, 0x88,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_min_lock_cost_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_last_lock_cost_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDE, 0x7B, 0x71, 0xFA, 0xEA, 0x4B, 0x83, 0x18, 0x8E, 0x1A, 0xA2, 0x2B,
                0x1F, 0x79, 0x23, 0x7C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_last_lock_cost_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_lock_reduction_interval_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x67, 0xD5, 0x74, 0x0B, 0x25, 0xF3, 0xAE, 0x7A, 0xEA, 0x68, 0x12, 0x3B,
                0xDC, 0xDC, 0x6B, 0xD4,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_lock_reduction_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_cut_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE7, 0x99, 0x29, 0x0D, 0x4A, 0x08, 0x8A, 0xDA, 0x42, 0xCF, 0x32, 0xB5,
                0x91, 0xC6, 0x92, 0x03,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_cut_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_cut_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x84, 0x28, 0x7E, 0xE5, 0xB7, 0x33, 0xA5, 0x03, 0xA6, 0xD7, 0xF0, 0x08,
                0xEC, 0xE5, 0x1B, 0xA7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_owner_cut_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_emission_weights_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDC, 0x1C, 0x92, 0xFF, 0xDD, 0x63, 0x6C, 0xE0, 0xBB, 0x9F, 0x56, 0x80,
                0xDF, 0xB6, 0x1D, 0x56,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_emission_weights_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_522(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_522(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_created_via_lease_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x24, 0xB1, 0xA6, 0xF9, 0x4A, 0x6C, 0x61, 0xC0, 0xEE, 0x21, 0xFF, 0xB7,
                0xF6, 0x69, 0x79, 0x9E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_created_via_lease_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x94, 0x32, 0xD3, 0x47, 0xDB, 0x1C, 0xB7, 0x0C, 0xE5, 0x15, 0xB7, 0xA0,
                0x97, 0xBB, 0x84, 0xD9,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_nominator_min_required_stake_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x60, 0x08, 0x28, 0xB7, 0x36, 0xCF, 0xD9, 0x77, 0xB2, 0x4A, 0x0D, 0x25,
                0x28, 0xA8, 0xA2, 0xE8,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_nominator_min_required_stake_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_version_key_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2E, 0x7B, 0xA6, 0x19, 0xCE, 0x99, 0x41, 0x99, 0xD3, 0xA3, 0x06, 0x2C,
                0x76, 0x36, 0xBE, 0x4C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_version_key_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_rate_limited_block_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorRateLimitKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7E, 0x1A, 0xCD, 0xAA, 0x20, 0x02, 0xF0, 0x50, 0x58, 0x24, 0xE2, 0x5A,
                0x59, 0x0C, 0x1B, 0x71,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_523(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_rate_limited_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transfer_toggle_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC0, 0xF3, 0xF3, 0x0C, 0x1D, 0xAD, 0x99, 0x77, 0x10, 0x5A, 0x0D, 0x9B,
                0xCA, 0xC7, 0x85, 0xB9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transfer_toggle_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_locked_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0B, 0x23, 0x9B, 0x14, 0xAA, 0xBF, 0xF7, 0x25, 0xA6, 0x72, 0x26, 0xCF,
                0xB6, 0x01, 0x16, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_locked_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_largest_locked_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x30, 0x75, 0xC6, 0x2B, 0x2F, 0x25, 0x91, 0xE0, 0x61, 0x6B, 0x59, 0xD0,
                0x57, 0xA8, 0x76, 0xD2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_largest_locked_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tempo_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x76, 0x41, 0x38, 0x4B, 0xB3, 0x39, 0xF3, 0x75, 0x8A, 0xCD, 0xDF, 0xD7,
                0x05, 0x3D, 0x33, 0x17,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tempo_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_epoch_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x90, 0x01, 0x0C, 0x37, 0x12, 0x4C, 0x14, 0x14, 0x60, 0x41, 0x45, 0x2F,
                0x9F, 0xFB, 0xA0, 0xDF,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_epoch_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_epoch_at_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x33, 0x28, 0xB1, 0x42, 0xE3, 0x0B, 0x57, 0xE4, 0x7A, 0x52, 0x64, 0x8B,
                0xA1, 0x10, 0xE3, 0xA7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_epoch_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_epoch_index_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4F, 0x10, 0x1D, 0x7A, 0x30, 0xAE, 0x31, 0xC7, 0xAB, 0x30, 0x99, 0x20,
                0x6C, 0x5A, 0xE1, 0x2B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_epoch_index_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_activity_cutoff_factor_milli_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x32, 0x0E, 0x4E, 0xAF, 0xC2, 0x9F, 0xB1, 0xA8, 0x57, 0x11, 0xF8, 0xA3,
                0xA2, 0x08, 0xAA, 0xE2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_activity_cutoff_factor_milli_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_first_emission_block_number_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE4, 0xCF, 0xEE, 0x4E, 0x36, 0xF2, 0x41, 0x9D, 0x88, 0x63, 0xA3, 0xFD,
                0xA6, 0x5C, 0x42, 0x8F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_first_emission_block_number_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_mechanism_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x30, 0x6A, 0xFC, 0xE6, 0x53, 0xCF, 0x1D, 0xFD, 0x63, 0x33, 0xA3, 0xC3,
                0x0D, 0x8D, 0x34, 0x7E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_mechanism_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnetwork_n_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA1, 0x04, 0x8E, 0x9D, 0x24, 0x41, 0x71, 0x85, 0x2D, 0xFE, 0x8D, 0xB3,
                0x14, 0xDC, 0x68, 0xCA,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnetwork_n_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_networks_added_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0E, 0x30, 0x45, 0x0F, 0xC4, 0xD5, 0x07, 0xA8, 0x46, 0x03, 0x2A, 0x7F,
                0xA6, 0x5D, 0x9A, 0x43,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_networks_added_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_state_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x53, 0x38, 0xDA, 0x09, 0x35, 0xE4, 0x63, 0xF9, 0x78, 0xD6, 0x02, 0xD0,
                0x57, 0xCE, 0xC3, 0xB8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_state_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetLifecycleState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_525(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_525(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_is_network_member_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorIsNetworkMemberKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xEA, 0x6A, 0xA4, 0xE8, 0x1A, 0x33, 0xD2, 0xC1, 0x20, 0xEF, 0x55, 0x20,
                0x3E, 0x0E, 0xB5, 0x60,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_is_network_member_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_allowed_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD5, 0xFE, 0x74, 0xDA, 0x02, 0xC7, 0xB4, 0xBB, 0xB3, 0x40, 0xFB, 0x36,
                0x8E, 0xEE, 0x3E, 0x77,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_allowed_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_pow_registration_allowed_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD9, 0x60, 0x9D, 0x5B, 0xBF, 0x07, 0x47, 0x1B, 0x2A, 0x75, 0x3B, 0x5A,
                0x25, 0x76, 0xFF, 0x70,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_pow_registration_allowed_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_pow_registration_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAD, 0x6C, 0x39, 0x45, 0x3D, 0x21, 0x35, 0xAC, 0x5A, 0x9E, 0x70, 0xC4,
                0x8A, 0x14, 0x3D, 0x62,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_pow_registration_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registered_at_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x27, 0x1D, 0x29, 0xB9, 0xB7, 0x17, 0xCE, 0x3D, 0x8C, 0x57, 0x1F, 0x1C,
                0xBC, 0x18, 0x0F, 0xA2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registered_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_registered_subnet_counter_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x29, 0xB0, 0xB4, 0xBC, 0xDA, 0x19, 0x2C, 0x1C, 0xF5, 0x96, 0xD8, 0x79,
                0xA4, 0xE8, 0x73, 0xA6,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_registered_subnet_counter_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_server_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7F, 0x31, 0xAF, 0xA3, 0xE0, 0x70, 0xAC, 0x1D, 0x98, 0xB1, 0x54, 0x68,
                0x87, 0x92, 0x76, 0x09,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_server_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_validator_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x64, 0x59, 0xB8, 0x61, 0xFC, 0x6B, 0x4D, 0x87, 0xD2, 0x51, 0x5A, 0x77,
                0xA9, 0x50, 0xDF, 0x0B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_validator_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_root_alpha_divs_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xED, 0x70, 0xB5, 0xBA, 0x35, 0x10, 0x91, 0x8E, 0x3A, 0x9B, 0x3D, 0x1D,
                0x02, 0x20, 0xBA, 0x2D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_root_alpha_divs_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_owner_cut_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x61, 0x9F, 0xC1, 0xD9, 0x02, 0x02, 0x0B, 0x66, 0x27, 0xD9, 0x0E, 0x16,
                0xDE, 0x3D, 0xD5, 0x52,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_owner_cut_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_cut_accrued_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x3E, 0x80, 0xD8, 0x66, 0x11, 0x6F, 0xA2, 0x49, 0x34, 0x55, 0xA4, 0x2E,
                0x86, 0xA5, 0xD4, 0xDC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_cut_accrued_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_burned_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1E, 0xAC, 0x62, 0x22, 0xEB, 0xBA, 0x7F, 0xEB, 0xA4, 0xCA, 0x36, 0xA9,
                0x47, 0x36, 0x81, 0x5E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_burned_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_509(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_509(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_burned_auto_burn_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x10, 0xC4, 0x0D, 0xB0, 0x07, 0x9D, 0x05, 0x5D, 0x80, 0xE9, 0x7E, 0xD6,
                0xB8, 0xC2, 0x6C, 0xC9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_burned_auto_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_burned_auto_recycle_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDA, 0x68, 0xE4, 0x1D, 0x78, 0xD2, 0xED, 0xAB, 0xC5, 0xCD, 0xF8, 0x64,
                0x30, 0xDA, 0x5A, 0xDC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_burned_auto_recycle_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_blocks_since_last_step_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x63, 0xF9, 0x34, 0xE4, 0x8E, 0x59, 0xBF, 0x94, 0x13, 0xDE, 0x42, 0x76,
                0x05, 0xFA, 0xA0, 0x24,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_blocks_since_last_step_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_mechansim_step_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x90, 0xA5, 0x92, 0x74, 0x34, 0x31, 0x6F, 0xF8, 0x8C, 0x68, 0xF6, 0x5C,
                0xD3, 0x90, 0xBB, 0x70,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_mechansim_step_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_yuma_step_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAC, 0xA7, 0xF3, 0x3B, 0xE9, 0x51, 0x1F, 0xE1, 0xBC, 0xD4, 0x5C, 0x2F,
                0xB4, 0x9B, 0xE9, 0x68,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_yuma_step_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_null_pruning_target_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAD, 0xB5, 0xC9, 0xED, 0x42, 0x67, 0xBA, 0x2E, 0x7A, 0x32, 0xDA, 0x70,
                0xBC, 0xB2, 0xE1, 0x16,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_null_pruning_target_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_saved_yuma_max_allowed_validators_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x77, 0x21, 0xDC, 0xFA, 0x5F, 0x49, 0x2C, 0x5B, 0x0E, 0xA6, 0x51, 0x70,
                0x9B, 0x79, 0x6C, 0x5E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_saved_yuma_max_allowed_validators_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x36, 0xE3, 0xE8, 0x21, 0x52, 0xC8, 0x75, 0x82, 0x67, 0x39, 0x5F, 0xE5,
                0x24, 0xFB, 0xBD, 0x16,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_hotkey_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x68, 0xB7, 0x55, 0x34, 0x99, 0x63, 0x3F, 0xE0, 0x5C, 0xAF, 0x4D, 0x8A,
                0x51, 0xAE, 0xFE, 0x5C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_owner_hotkey_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_owner_hotkey_lost_block_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLastOwnerHotkeyLostBlockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x3E, 0x8B, 0x34, 0x8B, 0x95, 0x9E, 0x4A, 0x82, 0x46, 0x28, 0x5B, 0x73,
                0x42, 0x4B, 0x13, 0xA6,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_owner_hotkey_lost_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_owner_hotkey_promoted_block_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLastOwnerHotkeyPromotedBlockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x9A, 0x07, 0x93, 0xC4, 0xD3, 0xD7, 0xF4, 0x21, 0xF3, 0xA0, 0xF1, 0xA1,
                0x59, 0xF3, 0x08, 0xD3,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_owner_hotkey_promoted_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_recycle_or_burn_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x30, 0x82, 0x3B, 0xC1, 0x35, 0x3B, 0xFE, 0x6C, 0xB2, 0x62, 0x41, 0x3A,
                0x5B, 0xD7, 0xA0, 0x23,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_recycle_or_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRecycleOrBurnEnum>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_354(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_354(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_serving_rate_limit_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1F, 0xBB, 0xA0, 0x53, 0x86, 0x5C, 0x94, 0xFC, 0xC1, 0xB4, 0x17, 0xB4,
                0x1C, 0xC9, 0xE6, 0x3A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_serving_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_rho_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x8F, 0xEE, 0x64, 0x08, 0x99, 0x8B, 0x8E, 0x8D, 0xBF, 0x2A, 0x60, 0x12,
                0x4C, 0x2C, 0x73, 0x07,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_rho_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_sigmoid_steepness_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD7, 0x3D, 0x53, 0x04, 0xE0, 0x06, 0xB3, 0x87, 0x79, 0x63, 0x5F, 0xE6,
                0x72, 0xEA, 0x41, 0xE1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_sigmoid_steepness_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<i16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_46(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_46(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_kappa_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x06, 0xD2, 0x2D, 0xC7, 0x81, 0xF4, 0x4E, 0x50, 0x6E, 0x51, 0x70, 0x7F,
                0xAB, 0x5E, 0xEA, 0x4D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_kappa_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_registrations_this_interval_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2F, 0xD6, 0x8E, 0x6F, 0x37, 0x59, 0x8F, 0x67, 0x9D, 0x06, 0x98, 0x93,
                0x0B, 0x5B, 0xBB, 0x47,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_registrations_this_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pow_registrations_this_interval_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFF, 0xAB, 0xB5, 0x84, 0x68, 0x8C, 0x82, 0xA9, 0xB0, 0x1A, 0x05, 0x27,
                0xF0, 0xAF, 0xD3, 0xDB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pow_registrations_this_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_registrations_this_interval_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x64, 0xB6, 0x16, 0x84, 0x14, 0x91, 0x63, 0x25, 0xE7, 0xCB, 0x4F, 0x3F,
                0x47, 0x69, 0x1E, 0x11,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_registrations_this_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_allowed_uids_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC0, 0x3A, 0x24, 0xAA, 0xCF, 0x67, 0x37, 0x72, 0x95, 0x1F, 0x4F, 0xB0,
                0xE9, 0x52, 0x3A, 0xFE,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_allowed_uids_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_allowed_uids_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFA, 0xBE, 0x6B, 0x13, 0x1D, 0x9F, 0xA6, 0xE6, 0xD6, 0xCA, 0xCB, 0xE7,
                0x58, 0x6C, 0x3B, 0x8A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_allowed_uids_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_immunity_period_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB6, 0x52, 0x2C, 0xFE, 0x03, 0x43, 0x3E, 0x9E, 0x10, 0x1A, 0x25, 0x8E,
                0xE2, 0xF5, 0x80, 0xAB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_immunity_period_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_activity_cutoff_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC5, 0x7F, 0xC7, 0x24, 0x0B, 0x4E, 0x0C, 0x44, 0x4A, 0x01, 0x0D, 0x7F,
                0xE8, 0x3E, 0xC3, 0xEC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_activity_cutoff_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_weights_limit_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x91, 0x9D, 0xB2, 0xFE, 0x18, 0x20, 0x3E, 0xBA, 0x89, 0x8C, 0xEE, 0x47,
                0x1E, 0xF1, 0x92, 0x40,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_weights_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_version_key_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD8, 0xCB, 0x0C, 0x06, 0x27, 0xA5, 0xCD, 0x77, 0x79, 0x7C, 0x62, 0x41,
                0x5D, 0xBE, 0xF9, 0x62,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_version_key_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_allowed_weights_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5C, 0xD1, 0xC9, 0x7E, 0xDF, 0x92, 0xBE, 0x29, 0x6F, 0xB8, 0xAE, 0x73,
                0xEE, 0x86, 0x11, 0x26,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_allowed_weights_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_allowed_validators_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x74, 0x1B, 0x88, 0x3D, 0x25, 0x19, 0xEE, 0xD9, 0x18, 0x57, 0x99, 0x3B,
                0xFD, 0x4D, 0xF0, 0xBA,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_allowed_validators_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_adjustment_interval_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x6C, 0x7D, 0x35, 0xD5, 0x59, 0x86, 0x90, 0xCE, 0xA1, 0x1D, 0xA9, 0x8F,
                0x2E, 0xF3, 0x2E, 0xBB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_adjustment_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_moving_average_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD8, 0x11, 0x7C, 0x57, 0x1C, 0xAF, 0xC5, 0x68, 0xCD, 0x7C, 0x63, 0xBC,
                0xA9, 0xD9, 0xE7, 0x85,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_moving_average_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_penalty_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x20, 0xB8, 0x65, 0x42, 0x8A, 0xDC, 0x94, 0xC5, 0xFA, 0x99, 0x23, 0x53,
                0xCB, 0x33, 0xC6, 0xE1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_penalty_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_reset_on_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA1, 0xFB, 0x27, 0x88, 0x0D, 0xDE, 0x77, 0x7E, 0x24, 0x94, 0x22, 0x30,
                0xF8, 0xE3, 0x6D, 0x14,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_reset_on_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_set_rate_limit_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2D, 0x91, 0x9F, 0x5B, 0x3B, 0x97, 0x0C, 0xD2, 0xC9, 0x16, 0x38, 0x87,
                0x2D, 0x3A, 0xA6, 0x4C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_set_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_timelocked_commits_per_hotkey_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xEE, 0xD2, 0x42, 0x2E, 0xC3, 0x11, 0xDC, 0x67, 0x37, 0x37, 0x0D, 0xE3,
                0x0A, 0x5E, 0xD8, 0x9F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_timelocked_commits_per_hotkey_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_2(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_2(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_validator_prune_len_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x95, 0xCE, 0xF0, 0x00, 0xD8, 0x46, 0x9A, 0x25, 0x55, 0xDD, 0x84, 0xD5,
                0xED, 0xE8, 0xA2, 0xD7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_validator_prune_len_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scaling_law_power_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x11, 0x60, 0x86, 0x0E, 0xA8, 0xC3, 0x36, 0xC4, 0xD4, 0x6F, 0xD5, 0x53,
                0x68, 0x30, 0xB6, 0x34,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scaling_law_power_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_target_registrations_per_interval_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x86, 0xCE, 0xA6, 0xDD, 0xBF, 0xB0, 0x37, 0x71, 0x4C, 0x1E, 0x67, 0x9C,
                0xC8, 0x32, 0x98, 0xA7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_target_registrations_per_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_adjustment_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC7, 0x61, 0xD9, 0x87, 0x88, 0xB0, 0xD5, 0x61, 0x68, 0xF5, 0x8B, 0xDF,
                0xC0, 0x44, 0x53, 0x24,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_adjustment_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commit_reveal_weights_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x8F, 0xB0, 0xD3, 0xEB, 0x3D, 0x4E, 0xA0, 0x11, 0x22, 0x65, 0x2B, 0x09,
                0xD1, 0xD4, 0x3C, 0x65,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commit_reveal_weights_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x01, 0xBE, 0x17, 0x55, 0xD0, 0x84, 0x18, 0x80, 0x29, 0x46, 0xBC, 0xA5,
                0x1B, 0x68, 0x63, 0x25,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_difficulty_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7D, 0x15, 0xDD, 0x66, 0xFB, 0xF0, 0xCB, 0xDA, 0x1D, 0x3A, 0x65, 0x1B,
                0x5E, 0x60, 0x6D, 0xF2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_difficulty_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_burn_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB5, 0xEB, 0xF5, 0xD6, 0x0C, 0x12, 0x9A, 0x11, 0x69, 0x73, 0xE3, 0x8C,
                0xD5, 0x93, 0xE6, 0xE6,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_burn_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x11, 0x3E, 0x5F, 0x8A, 0xE4, 0x32, 0xB7, 0x1A, 0x8C, 0x1A, 0xC6, 0x0F,
                0xD9, 0xD6, 0xFF, 0x2E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_difficulty_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7D, 0x1E, 0xF0, 0xAD, 0x35, 0xBE, 0x38, 0xA6, 0x5D, 0x72, 0x4C, 0xEB,
                0xE6, 0x7A, 0x08, 0x28,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_difficulty_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_difficulty_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD9, 0xA2, 0xE3, 0x75, 0x6C, 0x35, 0x2A, 0xDB, 0xA3, 0x11, 0xD5, 0xC8,
                0xE9, 0xB1, 0x65, 0x9B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_difficulty_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_adjustment_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x17, 0xA2, 0x9F, 0xEE, 0x99, 0xB3, 0xDC, 0x1F, 0xBF, 0x0F, 0x59, 0x57,
                0x57, 0x76, 0x88, 0x0A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_adjustment_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_registrations_this_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1B, 0x3F, 0xB8, 0xEA, 0xB7, 0x4D, 0x7B, 0x0B, 0xA5, 0x5C, 0x89, 0x2D,
                0x38, 0xFF, 0x23, 0xCC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_registrations_this_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ema_price_halving_blocks_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0C, 0x8A, 0x87, 0x70, 0x5B, 0xA8, 0x5A, 0x17, 0xDA, 0xA1, 0xBB, 0x11,
                0xF7, 0x89, 0x9D, 0xE1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ema_price_halving_blocks_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_rao_recycled_for_registration_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x06, 0x75, 0xEF, 0x84, 0xD5, 0xB0, 0x14, 0xBE, 0x06, 0xED, 0xA8, 0xFA,
                0xA5, 0x4A, 0x78, 0xFB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_rao_recycled_for_registration_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_epochs_per_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4E, 0xBD, 0x9A, 0x35, 0x9F, 0x3C, 0xE3, 0x11, 0xDC, 0xCE, 0x73, 0xCE,
                0x8F, 0xD4, 0xC9, 0x68,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_epochs_per_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_2(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_2(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tx_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA6, 0x0D, 0xAF, 0xA9, 0xAC, 0xB9, 0xB7, 0xB7, 0x6F, 0x9A, 0x4E, 0xEB,
                0x63, 0xB9, 0x1B, 0x44,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tx_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tx_delegate_take_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCA, 0x55, 0xE4, 0x78, 0x97, 0x24, 0x71, 0x74, 0xAC, 0xF8, 0x76, 0x9D,
                0x70, 0xE4, 0xEE, 0xA3,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tx_delegate_take_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tx_childkey_take_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x16, 0x84, 0xE0, 0x04, 0xC1, 0x99, 0x0C, 0x78, 0x84, 0xDD, 0x94, 0x64,
                0x7E, 0xE7, 0x47, 0x05,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tx_childkey_take_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_liquid_alpha_on_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x06, 0xFB, 0xF3, 0x2F, 0x30, 0xCE, 0x60, 0x05, 0x0A, 0x34, 0x37, 0x8B,
                0x09, 0xC7, 0x77, 0xD0,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_liquid_alpha_on_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_yuma3_on_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDD, 0x64, 0x0D, 0xA4, 0x3C, 0x4F, 0x8E, 0x3F, 0xEA, 0xBF, 0xDF, 0x1F,
                0x23, 0x2D, 0x85, 0x34,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_yuma3_on_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_values_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x3A, 0x16, 0x4C, 0x89, 0xCC, 0x5B, 0x42, 0x4C, 0x9F, 0x35, 0x32, 0xE6,
                0x79, 0x3E, 0x16, 0xAE,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_values_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU16U16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_526(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_526(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_liquid_alpha_consensus_mode_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x35, 0xC3, 0x29, 0x12, 0xD8, 0x6F, 0x93, 0x3C, 0xE8, 0x3C, 0xE4, 0xA0,
                0x34, 0xB2, 0x64, 0xF2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_liquid_alpha_consensus_mode_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorConsensusMode>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_72(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_72(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_epoch_consensus_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x12, 0xA2, 0xAF, 0xA5, 0x9D, 0x73, 0x89, 0xE4, 0x0B, 0x25, 0x64, 0x60,
                0xD9, 0xB1, 0xFD, 0xCD,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_epoch_consensus_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEpochConsensus>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_73(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_73(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subtoken_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE9, 0x34, 0x8E, 0x92, 0x24, 0xEA, 0x06, 0xC9, 0xC2, 0xDA, 0x12, 0xCE,
                0x69, 0xE6, 0x19, 0xC5,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subtoken_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_dissolve_cleanup_queue_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1B, 0x3F, 0x4F, 0xB9, 0x30, 0x9F, 0x90, 0xF6, 0xE2, 0x6D, 0x57, 0x67,
                0xA2, 0x11, 0x8E, 0xCA,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_dissolve_cleanup_queue_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorNetUidCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_198(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_198(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_current_dissolve_cleanup_status_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x45, 0x31, 0x44, 0x1A, 0xE7, 0x61, 0xF5, 0xC6, 0x83, 0x42, 0x32, 0x98,
                0xB9, 0x5C, 0x35, 0x14,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_current_dissolve_cleanup_status_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDissolveCleanupStatus>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_527(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_527(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_queue_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x73, 0x17, 0xBF, 0xA2, 0xE1, 0xD0, 0x79, 0x76, 0xBF, 0x90, 0xEE, 0x45,
                0x7A, 0xB9, 0x2D, 0x9C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_queue_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorNetworkRegistrationInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_530(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_530(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_lock_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x82, 0x8D, 0x41, 0x6E, 0xD1, 0x21, 0x6E, 0x12, 0xAB, 0xBD, 0x34, 0x98,
                0x3D, 0x9A, 0x85, 0xA7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_lock_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_escrow_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBD, 0x51, 0xB3, 0x7A, 0x56, 0x09, 0x10, 0x7A, 0x4C, 0x01, 0x69, 0xB2,
                0x71, 0xEC, 0x01, 0x21,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_escrow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32TaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_532(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_532(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorVotingPowerKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x51, 0xBD, 0x4E, 0xD5, 0x7D, 0xB4, 0xF0, 0xDA, 0x02, 0x79, 0x25, 0x59,
                0x80, 0x5C, 0x9E, 0x71,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_voting_power_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5F, 0xB7, 0x9F, 0x65, 0x77, 0xEA, 0xFB, 0x01, 0x6B, 0xBC, 0xFB, 0xAF,
                0xE6, 0x5C, 0xC6, 0x8B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_total_voting_power_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_tracking_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDD, 0x7C, 0xBB, 0xE0, 0xA2, 0x1A, 0x6A, 0xC9, 0xC2, 0x60, 0x99, 0xEB,
                0xE9, 0x59, 0x48, 0xB7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_tracking_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_disable_at_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4F, 0xF5, 0x2A, 0x60, 0xFF, 0xB4, 0xCE, 0x2C, 0x30, 0x3E, 0x7B, 0x28,
                0xD5, 0xFF, 0x0C, 0x9F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_disable_at_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_ema_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE7, 0x3C, 0xC3, 0x01, 0x8A, 0xB1, 0x12, 0x53, 0x48, 0x7C, 0x08, 0x33,
                0x66, 0xDA, 0xBA, 0x0A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_voting_power_ema_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_immune_owner_uids_limit_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xD2, 0xF2, 0x5F, 0x56, 0x8A, 0x6F, 0x87, 0x6B, 0x2E, 0x3F, 0x13, 0x78,
                0x4D, 0xCD, 0x77, 0x8A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_immune_owner_uids_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_stake_weight_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x77, 0xAD, 0x8C, 0xC9, 0x06, 0x4F, 0x1D, 0xA3, 0xA4, 0x45, 0x5D, 0x92,
                0xDB, 0x46, 0x61, 0xEF,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_stake_weight_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_186(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_186(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_uids_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorUidsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xAA, 0xB1, 0xB4, 0xE7, 0x8E, 0x1E, 0xA8, 0x30, 0x54, 0x62, 0xEE, 0x53,
                0xB3, 0x68, 0x6D, 0xC8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_uids_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_keys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorKeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x9F, 0x99, 0xA2, 0xCE, 0x71, 0x1F, 0x3A, 0x31, 0xB2, 0xFC, 0x05, 0x60,
                0x4C, 0x93, 0xF1, 0x79,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_43(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_loaded_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFA, 0x08, 0x10, 0xEC, 0xD6, 0x67, 0x5A, 0x5B, 0x1C, 0xA5, 0xBF, 0xA4,
                0x85, 0x31, 0xDA, 0xCA,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_loaded_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64U64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_534(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_534(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_active_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0F, 0x41, 0x32, 0x1F, 0x75, 0xDF, 0x7E, 0xA5, 0x12, 0x7B, 0xE2, 0xDB,
                0x49, 0x83, 0xC8, 0xB2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_active_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBoolCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_536(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_536(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_consensus_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x92, 0x5B, 0xD7, 0x63, 0x7D, 0x04, 0x9B, 0x4F, 0x25, 0x08, 0xE1, 0x4E,
                0xB4, 0x3B, 0x51, 0xA1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_consensus_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_537(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_537(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_consensus_by_mechanism_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUidStorageIndex>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x35, 0xB3, 0xB1, 0x67, 0x64, 0xB7, 0x09, 0x54, 0xDA, 0x5B, 0x8D, 0x5D,
                0x0B, 0x32, 0xBE, 0xDB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_consensus_by_mechanism_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_537(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_537(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_incentive_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUidStorageIndex>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x89, 0xC6, 0x9C, 0x2C, 0x41, 0x6B, 0x81, 0x05, 0xD3, 0x75, 0x01, 0x39,
                0x4F, 0x4D, 0xE8, 0x49,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_incentive_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_537(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_537(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_dividends_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x86, 0x75, 0x2D, 0x66, 0xF1, 0x14, 0x80, 0xEC, 0xEF, 0x37, 0x76, 0x9C,
                0xDD, 0x73, 0x6B, 0x9B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_dividends_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_537(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_537(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x93, 0x91, 0x6A, 0xF5, 0x63, 0xE2, 0x31, 0x3A, 0x57, 0x4D, 0x6C, 0xD4,
                0x8C, 0xAE, 0xC1, 0xA5,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalanceCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_58(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_58(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_update_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUidStorageIndex>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x69, 0x6E, 0x26, 0x2A, 0x16, 0xE5, 0x22, 0x55, 0xA6, 0x9D, 0x8A, 0xCD,
                0x79, 0x35, 0x41, 0x46,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_update_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_74(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_74(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_validator_trust_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x37, 0x2B, 0x10, 0xCE, 0x52, 0x0C, 0x75, 0x62, 0x85, 0x79, 0x6E, 0x43,
                0x6E, 0x44, 0x31, 0x8E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_validator_trust_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_537(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_537(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_validator_permit_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x56, 0xAF, 0x5B, 0x07, 0xAC, 0xE5, 0x9D, 0xA2, 0xC9, 0xD7, 0xF0, 0xD4,
                0x8B, 0xC9, 0x31, 0x43,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_validator_permit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBoolCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_536(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_536(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorWeightsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA1, 0xE7, 0x03, 0x60, 0x61, 0xF4, 0x84, 0xBC, 0x30, 0x48, 0xA6, 0x4B,
                0x64, 0xE3, 0x5E, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_43(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weights_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU16U16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_539(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_539(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBondsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x56, 0x41, 0x28, 0x52, 0x62, 0xB8, 0xF9, 0x70, 0xE4, 0xCB, 0xAA, 0xFB,
                0xFF, 0x8D, 0x6A, 0xB0,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_43(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_bonds_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU16U16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_539(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_539(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_block_at_registration_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockAtRegistrationKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x53, 0x06, 0x00, 0x0B, 0x65, 0xAA, 0x58, 0xC9, 0x7B, 0xF9, 0x8A, 0xD9,
                0xF8, 0x61, 0x90, 0x49,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_43(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_block_at_registration_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_axons_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAxonsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB4, 0xE0, 0xC7, 0xB1, 0xD5, 0xF7, 0x49, 0x94, 0xFC, 0xD5, 0x8C, 0x28,
                0xAB, 0x60, 0x1F, 0xEC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_axons_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAxonInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_540(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_540(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_neuron_certificates_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronCertificatesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x80, 0x5F, 0x1C, 0x4B, 0x7F, 0x54, 0xD8, 0xF4, 0x20, 0x80, 0x70, 0xBF,
                0xC7, 0x77, 0xE2, 0xDB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_neuron_certificates_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronCertificate>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_541(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_541(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_prometheus_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorPrometheusKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE2, 0xCB, 0x8F, 0xD8, 0xF8, 0xE0, 0x97, 0x86, 0x2C, 0x62, 0x55, 0x75,
                0x3A, 0x3C, 0x78, 0x8A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_prometheus_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPrometheusInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_543(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_543(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_services_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorServicesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBE, 0xBC, 0x5B, 0x76, 0x15, 0x2D, 0xDD, 0x09, 0xE4, 0x3C, 0xD7, 0x04,
                0x6D, 0x10, 0x4A, 0x27,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_services_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorServiceInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_544(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_544(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_identities_v2_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC1, 0xE9, 0x09, 0x42, 0xF0, 0x6A, 0xE0, 0x0A, 0x13, 0x6F, 0x10, 0x58,
                0xB9, 0x09, 0xEF, 0xC9,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_identities_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorChainIdentityV2>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_545(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_545(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_identities_v3_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC7, 0xCB, 0x97, 0x86, 0xB2, 0x86, 0xB6, 0x80, 0xCA, 0x20, 0x4A, 0x6C,
                0x09, 0x20, 0xEE, 0x52,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_identities_v3_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetIdentityV3>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_71(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_71(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_key_last_block_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionKeyLastBlockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x06, 0x1A, 0x55, 0x36, 0xCD, 0xDC, 0x3D, 0x3B, 0x3B, 0xED, 0x00, 0xEB,
                0x37, 0xDE, 0xE6, 0xC2,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_43(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_key_last_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_tx_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5B, 0x0C, 0xC6, 0x01, 0x8D, 0x94, 0x19, 0x6C, 0x3A, 0xF4, 0x16, 0x51,
                0xD9, 0xFE, 0x3C, 0x01,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_tx_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_tx_block_child_key_take_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x3D, 0x5D, 0xA6, 0x09, 0x12, 0x29, 0x82, 0x93, 0x87, 0x13, 0xA0, 0xD4,
                0xB2, 0x27, 0x12, 0x8E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_tx_block_child_key_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_tx_block_delegate_take_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x76, 0x30, 0x4B, 0x32, 0x98, 0x47, 0xC9, 0xC9, 0xEB, 0xA8, 0x57, 0xCC,
                0x16, 0xAA, 0xD0, 0x2C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_tx_block_delegate_take_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_stake_threshold_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x78, 0x2D, 0x99, 0xEB, 0xAA, 0x64, 0xA1, 0xBA, 0x18, 0xB3, 0xE8, 0xCD,
                0xA1, 0x04, 0x73, 0x27,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_stake_threshold_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pool_liquidity_tax_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4D, 0xF2, 0x52, 0x33, 0xA2, 0x00, 0x7B, 0x49, 0x79, 0xF8, 0x7E, 0xA9,
                0xF5, 0x74, 0x3B, 0xD7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pool_liquidity_tax_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_pool_liquidity_tax_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x06, 0x00, 0xF5, 0x24, 0xFD, 0x5F, 0x54, 0x3C, 0x88, 0x47, 0x0E, 0x23,
                0xC9, 0x39, 0x48, 0xA9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_pool_liquidity_tax_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64TaoBalanceAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_547(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_547(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staker_yield_half_life_blocks_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x89, 0xDB, 0x9A, 0xC8, 0xA3, 0x96, 0x43, 0x44, 0xAA, 0xE4, 0xEF, 0x98,
                0x60, 0xD9, 0x77, 0x2E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staker_yield_half_life_blocks_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_staker_yield_ema_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC6, 0x5F, 0xE1, 0xB7, 0x62, 0x3E, 0x85, 0xEA, 0x35, 0x4C, 0x80, 0x1B,
                0x31, 0xAE, 0x35, 0xF8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_staker_yield_ema_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_staker_yield_stake_peak_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA9, 0xE1, 0x7B, 0xBC, 0xA0, 0xEF, 0x87, 0xAC, 0x77, 0x21, 0x44, 0xFE,
                0xA4, 0x1C, 0xDB, 0x8C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_staker_yield_stake_peak_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weight_commits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorWeightCommitsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x9F, 0x14, 0xC8, 0xE8, 0x79, 0xF1, 0xAD, 0xFB, 0x03, 0xDB, 0x48, 0x1D,
                0x61, 0xF6, 0x79, 0x8C,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_weight_commits_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleH256U64U64U64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_549(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_549(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_timelocked_weight_commits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTimelockedWeightCommitsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x11, 0x9E, 0x1C, 0x42, 0x8F, 0xF5, 0xC7, 0xC6, 0xDA, 0xC4, 0xC8, 0x88,
                0xA1, 0x0D, 0x14, 0x43,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_7(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_timelocked_weight_commits_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64BytesU64Cursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_552(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_552(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crv3_weight_commits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCrv3WeightCommitsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x53, 0x11, 0x52, 0xD6, 0x00, 0x03, 0x53, 0x76, 0xDB, 0x57, 0xB2, 0x5E,
                0x95, 0xDB, 0x75, 0x9A,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_7(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crv3_weight_commits_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32BytesU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_554(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_554(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crv3_weight_commits_v2_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCrv3WeightCommitsV2Key>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDD, 0xDE, 0x4B, 0xAA, 0xD4, 0x2F, 0xF5, 0x91, 0xDF, 0x71, 0x0F, 0x43,
                0x85, 0x6F, 0x25, 0xCF,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_7(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crv3_weight_commits_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64BytesU64Cursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_552(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_552(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_reveal_period_epochs_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x8F, 0x23, 0x2B, 0xCB, 0xAC, 0x76, 0x8C, 0x1D, 0x62, 0x01, 0x85, 0x0C,
                0x60, 0xF1, 0x61, 0xED,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_reveal_period_epochs_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_coldkey_hotkey_stake_block_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLastColdkeyHotkeyStakeBlockKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFC, 0x2E, 0x7B, 0x90, 0x6F, 0x93, 0x66, 0xB1, 0x3A, 0x88, 0xEF, 0xDA,
                0x38, 0xA9, 0xB5, 0xE1,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_last_coldkey_hotkey_stake_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_stake_unlock_interval_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4E, 0x54, 0x1E, 0x10, 0xCB, 0xD6, 0x4F, 0x2B, 0x97, 0x72, 0x1F, 0x57,
                0x26, 0x2B, 0x53, 0x8F,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_stake_unlock_interval_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trading_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBC, 0x75, 0xFE, 0xFF, 0xBE, 0xDA, 0xC6, 0x87, 0x94, 0xFA, 0xFC, 0xB7,
                0xAC, 0x19, 0xDC, 0x60,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trading_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trading_frozen_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x97, 0xBB, 0x2A, 0x89, 0x81, 0xA4, 0x4D, 0x88, 0x86, 0xCB, 0xA4, 0xCA,
                0xA0, 0xDA, 0x81, 0x2B,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trading_frozen_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_daily_turnover_cap_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x73, 0xDE, 0xF7, 0x0A, 0x80, 0x9B, 0x5A, 0xAD, 0x3F, 0xBE, 0x9A, 0xD3,
                0x8A, 0x41, 0x8C, 0x98,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_daily_turnover_cap_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_max_slippage_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA1, 0xEE, 0x58, 0x40, 0xC1, 0xC5, 0x2F, 0x46, 0x50, 0xAE, 0x05, 0x49,
                0x4E, 0xAD, 0x20, 0xB8,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_max_slippage_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_refill_blocks_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x01, 0x26, 0xA4, 0xCC, 0xCA, 0x24, 0x8B, 0x13, 0x58, 0x2B, 0xED, 0xC9,
                0x17, 0x09, 0x89, 0xE7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_refill_blocks_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_price_reference_mode_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7B, 0xFA, 0x67, 0xA9, 0x39, 0xBA, 0xE4, 0xC9, 0x3C, 0x1A, 0xAB, 0x13,
                0x7C, 0x4A, 0x5A, 0x41,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_price_reference_mode_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketTradePriceReference>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_98(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_98(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_min_trade_tao_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x98, 0xFB, 0x94, 0xBE, 0xDA, 0x2B, 0xCA, 0xED, 0x72, 0x0E, 0xDE, 0x7C,
                0x07, 0x05, 0xCD, 0xB3,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_min_trade_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_liquidity_cap_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5E, 0xC1, 0x35, 0xAB, 0xA6, 0x97, 0xAB, 0x44, 0x58, 0x1B, 0x96, 0xDE,
                0xC9, 0x6C, 0xA5, 0xEC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_liquidity_cap_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_row_dust_cap_tao_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF9, 0xEF, 0x3C, 0xD6, 0x64, 0xF7, 0xAA, 0x81, 0x8B, 0x1A, 0x63, 0x67,
                0x74, 0xE4, 0x75, 0x9F,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_row_dust_cap_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_row_dust_bps_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x4D, 0x81, 0x4B, 0x03, 0xF5, 0xD7, 0x23, 0x92, 0xD0, 0x58, 0x0A, 0x4C,
                0x87, 0xF5, 0xBA, 0x01,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_row_dust_bps_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_slice_dust_tao_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x17, 0xD4, 0xD3, 0xDD, 0x7E, 0x23, 0x55, 0xF4, 0x09, 0xFF, 0xEB, 0xD6,
                0xFC, 0x57, 0xAF, 0xF6,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_slice_dust_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_forfeit_cap_tao_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x49, 0xC5, 0x5D, 0xFB, 0x8D, 0xC0, 0xDD, 0x8F, 0x36, 0xE5, 0x95, 0x2E,
                0xAE, 0x37, 0x40, 0x73,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claim_forfeit_cap_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_bucket_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB8, 0xD1, 0x4E, 0x31, 0x30, 0x0F, 0x48, 0x59, 0xC4, 0xE2, 0xC5, 0xD1,
                0xB0, 0x2B, 0xC8, 0x9E,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_trade_bucket_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64U64>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_basket_rows_opened_at_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFA, 0xD2, 0xAF, 0x18, 0x3C, 0xA8, 0x28, 0x96, 0x74, 0xF6, 0xA8, 0x5C,
                0xA6, 0xB3, 0x98, 0x1A,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_rows_opened_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64U32>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_basket_rows_counted_at_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x13, 0xBE, 0x7E, 0xB0, 0x97, 0x36, 0xDD, 0xF7, 0x86, 0x6D, 0x4A, 0xF5,
                0x1B, 0x2E, 0x89, 0xFA,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_rows_counted_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleU64U32OptRootClaimHotkeyWork>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_558(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_558(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_liquidity_used_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketLiquidityUsedKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x6D, 0x71, 0x8D, 0x2B, 0xD7, 0xA3, 0xA1, 0x5C, 0x34, 0x0D, 0xA4, 0xEF,
                0x7C, 0xB1, 0xA7, 0x33,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_liquidity_used_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64U64>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_basket_concentration_cap_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x76, 0xF5, 0xAC, 0xD8, 0xE0, 0x1D, 0xF5, 0x64, 0x18, 0x55, 0x76, 0xD0,
                0x62, 0xB0, 0x45, 0x4B,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_concentration_cap_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_claimable_threshold_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x6D, 0xFC, 0xFE, 0x38, 0xE0, 0xEE, 0xB3, 0x5F, 0x31, 0x0E, 0x64, 0xB5,
                0x3A, 0x42, 0x87, 0x6B,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_claimable_threshold_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_355(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_355(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_claimable_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xEF, 0x05, 0xC4, 0xC7, 0x49, 0xB3, 0xD7, 0x14, 0xAA, 0xAB, 0xB1, 0xF0,
                0xC5, 0xC0, 0xF2, 0x3E,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_claimable_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidFixedI128Cursor>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_root_claimed_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorRootClaimedKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x35, 0xC1, 0x66, 0xDA, 0x6D, 0xEA, 0x59, 0x6E, 0xF3, 0xA1, 0x55, 0x2D,
                0xAE, 0x9E, 0xA8, 0x2D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_root_claimed_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::U128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_9(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_9(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_shares_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x1C, 0x6A, 0x45, 0x17, 0x33, 0xA5, 0x65, 0xB9, 0xC5, 0x89, 0xCB, 0x3C,
                0xCF, 0x24, 0xA7, 0xB8,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_shares_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_rate_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x9E, 0xF2, 0x5D, 0x90, 0x3E, 0x0B, 0x1B, 0xCD, 0xB3, 0x61, 0x7F, 0x9E,
                0xE1, 0x45, 0x87, 0x26,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedI128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_355(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_355(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_baseline_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0F, 0x5F, 0x6D, 0xF3, 0xB2, 0x9D, 0xFC, 0x78, 0x4A, 0x6C, 0xC2, 0xB3,
                0x15, 0x23, 0x7D, 0xDC,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_baseline_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBaselineOf>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_564(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_564(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_twr_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x20, 0xCC, 0xBF, 0x19, 0x1C, 0xEE, 0x8F, 0x58, 0x87, 0x73, 0xF2, 0x7F,
                0x97, 0x3F, 0x31, 0x86,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_twr_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_index_snapshot_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x89, 0x62, 0x55, 0x6B, 0x63, 0x28, 0xC9, 0xFF, 0x4B, 0x98, 0xE3, 0x39,
                0x09, 0x6C, 0x5C, 0xB9,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_index_snapshot_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaIndexSnapshotOf>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_565(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_565(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_index_sweep_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA2, 0xAD, 0x9A, 0x99, 0xFE, 0x06, 0xB1, 0xC9, 0xA0, 0x85, 0x5C, 0xF8,
                0x8F, 0xB8, 0xD7, 0x6E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_index_sweep_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaIndexSweepOf>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_566(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_566(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_index_fund_sample_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC8, 0x79, 0xA6, 0x70, 0xD0, 0x90, 0x88, 0xE0, 0xA7, 0x17, 0xDC, 0xE9,
                0x7D, 0x64, 0x90, 0x4D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_beta_index_fund_sample_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaIndexFundSampleOf>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_567(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_567(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claimed_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketClaimedKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x59, 0x83, 0x69, 0x3A, 0x37, 0x70, 0x63, 0x1D, 0x71, 0xC8, 0x28, 0xA4,
                0x48, 0x4B, 0x26, 0x78,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_claimed_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::I128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_356(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_356(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_deposited_tao_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0A, 0xD6, 0x59, 0x8C, 0x8C, 0xD5, 0xB0, 0x9D, 0xD7, 0x5A, 0x13, 0xC5,
                0x82, 0xB5, 0xA0, 0x6B,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_deposited_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_redeemed_tao_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0B, 0x98, 0x1E, 0x08, 0x62, 0x26, 0x99, 0xB8, 0x53, 0x46, 0xE7, 0xD1,
                0x02, 0xA0, 0x9A, 0xEA,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_basket_redeemed_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staking_coldkeys_by_index_encode(
    key: Option<core::ptr::NonNull<u64>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xB0, 0x6F, 0x0A, 0xCE, 0x6F, 0xB8, 0xB6, 0x5C, 0xE4, 0x26, 0x11, 0x7C,
                0x0D, 0x96, 0x67, 0x75,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_7(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staking_coldkeys_by_index_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staking_coldkeys_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCE, 0x58, 0x36, 0x70, 0x68, 0x69, 0x20, 0xDA, 0x2F, 0x65, 0x5C, 0x5F,
                0x7A, 0x8C, 0x8D, 0x4D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_staking_coldkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_num_staking_coldkeys_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xFD, 0x1E, 0x21, 0x3E, 0x62, 0x7D, 0x3C, 0x5B, 0xB5, 0x48, 0x95, 0x50,
                0x2D, 0xC7, 0x4C, 0x3F,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_num_staking_coldkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_associated_evm_address_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAssociatedEvmAddressKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2E, 0xE3, 0xEA, 0x5C, 0xC2, 0x8F, 0xB0, 0xBC, 0xD7, 0xE9, 0xC9, 0x00,
                0x54, 0x4E, 0x35, 0xB2,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_43(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_associated_evm_address_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleH160U64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_568(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_568(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_associated_uids_by_evm_address_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorAssociatedUidsByEvmAddressKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x91, 0x05, 0x73, 0x15, 0xD7, 0x99, 0xF5, 0x01, 0xBA, 0xB1, 0x8B, 0x11,
                0xD6, 0xBB, 0x80, 0xDC,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_55(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_associated_uids_by_evm_address_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU16U64Cursor>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_subnet_leases_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC4, 0x62, 0x5E, 0xDD, 0xAC, 0xE8, 0x38, 0xAC, 0xD0, 0xD3, 0xD1, 0x8F,
                0x83, 0x77, 0x17, 0x31,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_leases_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetLease>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_573(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_573(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_lease_termination_hotkey_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x32, 0xA4, 0x21, 0x5C, 0x83, 0x22, 0x40, 0x42, 0x0E, 0x12, 0x3D, 0x71,
                0xAA, 0xC8, 0xC9, 0xF0,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_lease_termination_hotkey_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_lease_shares_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetLeaseSharesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x58, 0x26, 0x6D, 0xDC, 0x33, 0xE4, 0xEB, 0x43, 0xCA, 0xE5, 0xE8, 0x18,
                0x99, 0xD7, 0x4F, 0x3D,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_lease_shares_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_uid_to_lease_id_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x0A, 0x78, 0x08, 0x99, 0x2D, 0x92, 0x7D, 0xEF, 0x29, 0x4F, 0x80, 0xAB,
                0x9D, 0x5E, 0x0B, 0x48,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_uid_to_lease_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_next_subnet_lease_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xE0, 0x49, 0x0A, 0x59, 0x51, 0x5E, 0x75, 0x66, 0x81, 0xE1, 0x56, 0xB5,
                0x11, 0x28, 0xBA, 0xA8,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_next_subnet_lease_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_accumulated_lease_dividends_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA0, 0x07, 0xE5, 0x2D, 0xFB, 0x63, 0x00, 0x82, 0x3D, 0xDC, 0x03, 0x78,
                0x2F, 0xB1, 0xFD, 0x58,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_accumulated_lease_dividends_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_lease_unpaid_dividends_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetLeaseUnpaidDividendsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x16, 0x96, 0x51, 0x6E, 0x80, 0x62, 0x67, 0x1D, 0x54, 0xF4, 0x87, 0x5C,
                0x43, 0x1D, 0xDC, 0xE0,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_lease_unpaid_dividends_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commit_reveal_weights_version_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x70, 0xD1, 0xDA, 0x21, 0x92, 0x6E, 0x4E, 0x8E, 0xFD, 0xFB, 0x49, 0x7E,
                0xE5, 0x08, 0xD6, 0x11,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commit_reveal_weights_version_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_start_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x45, 0x07, 0x57, 0xA3, 0x3D, 0x9E, 0xE7, 0x31, 0x39, 0x12, 0x10, 0x04,
                0xB3, 0xB1, 0x0B, 0x2E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_network_registration_start_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_in_refund_deployment_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDC, 0x42, 0x5F, 0xA1, 0x2C, 0x08, 0x16, 0xE6, 0x36, 0xAF, 0x7A, 0x23,
                0xEC, 0x31, 0xD9, 0x77,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_in_refund_deployment_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_non_immune_uids_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA0, 0x59, 0x69, 0xC9, 0x78, 0xD1, 0x70, 0xE6, 0x6C, 0x89, 0xFD, 0x3E,
                0xF9, 0x1C, 0x2B, 0xB9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_min_non_immune_uids_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_mechanism_count_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x5D, 0xC7, 0xE6, 0x6B, 0x35, 0x5D, 0x6D, 0x40, 0x42, 0xCB, 0x21, 0x56,
                0x68, 0x84, 0x09, 0x4C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_max_mechanism_count_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMechId>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_80(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_80(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_emission_weights_rate_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA3, 0x1B, 0x20, 0x7C, 0xF2, 0x39, 0x1B, 0x66, 0xF1, 0x18, 0x1A, 0x7A,
                0x35, 0x15, 0xAC, 0x1D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_emission_weights_rate_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mechanism_count_current_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x60, 0x4F, 0xB9, 0x70, 0x37, 0xFE, 0xB8, 0x52, 0x2B, 0xF3, 0x7D, 0x42,
                0xD5, 0x4F, 0xA6, 0xE9,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mechanism_count_current_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMechId>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_80(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_80(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mechanism_emission_split_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBE, 0xAB, 0x26, 0x28, 0xB8, 0x47, 0x16, 0xC8, 0x18, 0xC2, 0x4A, 0x82,
                0x34, 0xE9, 0x68, 0x4C,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mechanism_emission_split_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorU16Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_186(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_186(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_half_life_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x98, 0x53, 0x5E, 0x87, 0xDC, 0x5E, 0x15, 0x11, 0xA8, 0x4E, 0x49, 0xD1,
                0x2B, 0xE3, 0x29, 0xCD,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_half_life_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_increase_mult_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x79, 0x6B, 0x7D, 0x2F, 0x6C, 0xD3, 0xE0, 0xDF, 0x95, 0x37, 0xF3, 0x8F,
                0xE1, 0xFC, 0xD3, 0xCC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_burn_increase_mult_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_collateral_lock_share_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA6, 0xD8, 0x5B, 0x0C, 0x83, 0xCA, 0x0D, 0x7E, 0x00, 0xA7, 0x44, 0x40,
                0x01, 0x9A, 0xF7, 0xDF,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_collateral_lock_share_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_collateral_drain_ratio_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x55, 0x48, 0xD3, 0x4C, 0xD4, 0x1C, 0xF1, 0x3E, 0x28, 0xEC, 0xD0, 0x1D,
                0xB8, 0x8C, 0x6D, 0x5F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_collateral_drain_ratio_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_collateral_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMinerCollateralKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBE, 0x2F, 0x10, 0xE8, 0xCE, 0x45, 0xBB, 0x67, 0x8B, 0x64, 0xF1, 0x1B,
                0x37, 0xF4, 0x01, 0x52,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_miner_collateral_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMinerCollateralState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_575(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_575(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_miner_collateral_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorColdkeyMinerCollateralKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x40, 0x73, 0x0E, 0x4A, 0x9C, 0xF4, 0x5F, 0xB0, 0xC5, 0xF4, 0x7A, 0xC1,
                0x16, 0xCA, 0x2D, 0x36,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_miner_collateral_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_collateral_hotkeys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorColdkeyCollateralHotkeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x27, 0x5A, 0x3C, 0xAA, 0x4C, 0x1F, 0x3C, 0x9D, 0xD4, 0x2D, 0x68, 0x39,
                0xAE, 0xEC, 0x50, 0x30,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_collateral_hotkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_576(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_576(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegateKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF2, 0xB9, 0x82, 0x08, 0x64, 0x1F, 0x97, 0x52, 0x5F, 0x79, 0x6D, 0x32,
                0x4F, 0x34, 0x88, 0xA1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_targets_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegateTargetsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x43, 0xE0, 0x87, 0x19, 0xDB, 0x56, 0x46, 0x49, 0x8B, 0x3F, 0x5D, 0x8C,
                0xFB, 0x8C, 0x75, 0x1A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_targets_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_purge_queue_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegatePurgeQueueKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x2D, 0x5C, 0xAA, 0xB4, 0xBB, 0x0E, 0x71, 0x41, 0x80, 0x55, 0xA6, 0x18,
                0xAE, 0xD0, 0xA4, 0xE8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_purge_queue_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptU16>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_move_queue_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegateMoveQueueKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x8B, 0x3B, 0x02, 0x9F, 0xA4, 0xB1, 0xEE, 0xC9, 0xD3, 0x58, 0xC5, 0xBD,
                0x5F, 0x38, 0x35, 0x22,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_move_queue_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPendingMechWeightDelegateMove>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_579(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_579(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_move_origins_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegateMoveOriginsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xA5, 0x40, 0xB0, 0xED, 0x65, 0xDA, 0x54, 0x3A, 0xB1, 0xD3, 0xDB, 0x33,
                0x74, 0x3B, 0x13, 0x45,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_move_origins_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_mechanism_moves_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegateMechanismMovesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x7A, 0x8F, 0xCD, 0x70, 0xF3, 0x7E, 0x5D, 0xA9, 0x6F, 0x4E, 0xB2, 0x90,
                0x00, 0x7B, 0x7D, 0xED,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_mechanism_moves_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_retirement_queue_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMechWeightDelegateRetirementQueueKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x76, 0x5B, 0xFE, 0x08, 0x3D, 0x87, 0xD5, 0x55, 0x74, 0x71, 0x43, 0x3E,
                0x9D, 0xA1, 0x99, 0x18,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mech_weight_delegate_retirement_queue_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC6, 0x32, 0xB2, 0x40, 0x25, 0xFE, 0x30, 0x07, 0x20, 0x41, 0x14, 0xBE,
                0xD2, 0x1C, 0xF6, 0x0C,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x08, 0x39, 0x93, 0x0F, 0x86, 0x49, 0xDB, 0x2A, 0xD5, 0xAF, 0xBB, 0x1B,
                0x06, 0x05, 0x6B, 0xF6,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_deposits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaDepositsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xF7, 0xFE, 0x2B, 0xF2, 0xB1, 0x94, 0x94, 0xED, 0x43, 0xD9, 0xFC, 0x0F,
                0xE2, 0x28, 0x3C, 0x37,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_deposits_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaDeposit>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_583(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_583(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_gamma_hotkeys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorColdkeyGammaHotkeysKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCB, 0xB3, 0x75, 0xAE, 0x0C, 0xA7, 0x8D, 0x39, 0x4C, 0x6D, 0x4E, 0x94,
                0x92, 0x64, 0x1A, 0x88,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_gamma_hotkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountId32Cursor>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_gamma_spent_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaSpentKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x95, 0x8E, 0x86, 0x92, 0x79, 0x66, 0x02, 0x6D, 0xD7, 0x1E, 0x95, 0x09,
                0xD1, 0x9E, 0xA6, 0xCE,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_spent_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_76(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_76(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_balances_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaBalancesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x42, 0xC1, 0x9B, 0x36, 0x84, 0xAC, 0xDE, 0x33, 0x91, 0xC5, 0xCC, 0xE1,
                0x9F, 0xAE, 0x98, 0xE3,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_gamma_balances_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_76(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_76(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_price_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x33, 0x77, 0xED, 0xA4, 0x98, 0xA1, 0xE1, 0xF8, 0x1D, 0x04, 0x41, 0xE2,
                0xB1, 0xD9, 0x00, 0x4E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_price_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xC7, 0x79, 0x9E, 0x92, 0x83, 0x21, 0x6C, 0x72, 0x92, 0xC3, 0x9D, 0x3A,
                0xBD, 0x3A, 0x8B, 0x45,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_588(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_588(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_gamma_emission_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x90, 0xF7, 0x7A, 0xD6, 0x43, 0x6A, 0xF6, 0xBC, 0x47, 0x5B, 0xB3, 0x51,
                0xE0, 0xB5, 0x83, 0x21,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_gamma_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_unconverted_gamma_emission_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorUnconvertedGammaEmissionKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x25, 0xD1, 0xD7, 0x9E, 0x12, 0x8C, 0xF8, 0x25, 0x7A, 0x27, 0xA0, 0xFB,
                0x65, 0xCA, 0x55, 0xD1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_unconverted_gamma_emission_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_emission_whitelisted_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x63, 0x7B, 0x0E, 0x4F, 0x66, 0xC6, 0x97, 0xC3, 0x95, 0x76, 0xC2, 0x8C,
                0xCB, 0x0D, 0xA1, 0x05,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_subnet_gamma_emission_whitelisted_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_usd_price_oracle_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x47, 0xB7, 0xA3, 0xCE, 0x69, 0x7A, 0xAB, 0x3D, 0x51, 0x83, 0x96, 0x15,
                0xE6, 0x14, 0x63, 0xA2,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_usd_price_oracle_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_usd_price_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xBE, 0xA0, 0x65, 0x6F, 0x32, 0xD4, 0x6E, 0xFC, 0x56, 0xC6, 0xD5, 0x8D,
                0xB0, 0xC9, 0xA6, 0x10,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_tao_usd_price_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoUsdPriceState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_590(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_590(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_auto_parent_delegation_enabled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x49, 0xE4, 0x91, 0xD8, 0xE1, 0x40, 0xF3, 0x88, 0x78, 0x45, 0x2D, 0x47,
                0xC0, 0x48, 0x59, 0x86,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_auto_parent_delegation_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_has_migration_run_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_15(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_has_migration_run_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_child_key_cooldown_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0x50, 0x3E, 0x4F, 0xE5, 0xF1, 0x39, 0xCA, 0xE8, 0xB9, 0xD0, 0x45, 0xE8,
                0x2E, 0x1C, 0x83, 0xA2,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pending_child_key_cooldown_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_v2_policy_snapshots_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xCD, 0x6D, 0xE5, 0x74, 0x98, 0xFB, 0xE8, 0x21, 0xD4, 0xFC, 0x2A, 0x48,
                0xAF, 0xC9, 0x49, 0x36,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_coldkey_swap_v2_policy_snapshots_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_disassociated_at_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF,
                0x05, 0x55, 0xDC, 0x88, 0x24, 0x82, 0xA7, 0x9C, 0x23, 0xB0, 0xD7, 0x48, 0x8D, 0x02,
                0x86, 0x14, 0x79, 0x9D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hotkey_disassociated_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_sudo_key_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x5C, 0x0D, 0x11, 0x76, 0xA5, 0x68, 0xC1, 0xF9, 0x29, 0x44, 0x34, 0x0D, 0xBF, 0xED,
                0x9E, 0x9C, 0x53, 0x0E, 0xBC, 0xA7, 0x03, 0xC8, 0x59, 0x10, 0xE7, 0x16, 0x4C, 0xB7,
                0xD1, 0xC9, 0xE4, 0x7B,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_sudo_key_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_multisig_multisigs_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisigMultisigsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x74, 0x44, 0x9C, 0xCA, 0x95, 0xDC, 0x5D, 0x0C, 0x00, 0xE7, 0x17, 0x35, 0xA6,
                0xD1, 0x7D, 0x3C, 0xD1, 0x5A, 0x3F, 0xD6, 0xE0, 0x4E, 0x47, 0xBE, 0xE3, 0x92, 0x2D,
                0xBF, 0xA9, 0x2C, 0x8D,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_1(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_multisig_multisigs_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMultisig>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_596(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_596(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_preimage_status_for_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4,
                0x48, 0x25, 0x55, 0xB1, 0xAE, 0x8E, 0xCE, 0xD5, 0x52, 0x2F, 0x3C, 0x40, 0x49, 0xBC,
                0x84, 0xED, 0xA4, 0xA8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_preimage_status_for_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOldRequestStatus>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_599(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_599(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_preimage_request_status_for_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4,
                0x48, 0x25, 0x50, 0x2C, 0x26, 0x0D, 0x5B, 0xBB, 0x45, 0x25, 0xCA, 0x0C, 0xED, 0x5C,
                0xD9, 0x43, 0x52, 0x40,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_preimage_request_status_for_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRequestStatus>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_preimage_preimage_for_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleH256U32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4,
                0x48, 0x25, 0x7C, 0x7D, 0xDA, 0x85, 0xC9, 0xC2, 0x97, 0x99, 0x9F, 0xD0, 0x22, 0x15,
                0xE8, 0xC8, 0xF9, 0xDE,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_605(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_preimage_preimage_for_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_606(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_606(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_incomplete_since_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9,
                0x9D, 0xF9, 0xF7, 0xBE, 0x9B, 0x0B, 0xF1, 0x6F, 0x84, 0xE5, 0x59, 0xA5, 0x81, 0x01,
                0xC8, 0x91, 0xD5, 0x23,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_incomplete_since_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_agenda_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9,
                0x9D, 0xF9, 0x16, 0x43, 0xF5, 0x41, 0x97, 0x18, 0x21, 0x9C, 0x95, 0x67, 0x9D, 0xDD,
                0x2D, 0x82, 0x55, 0x74,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_agenda_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptScheduledCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_608(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_608(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_retries_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32U32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9,
                0x9D, 0xF9, 0x47, 0x7F, 0x85, 0xB9, 0x54, 0xDC, 0x78, 0x60, 0x09, 0x6E, 0x6C, 0xA4,
                0x58, 0xD6, 0x0E, 0x65,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_89(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_retries_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRetryConfig>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_614(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_614(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_lookup_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorSchedulerLookupKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9,
                0x9D, 0xF9, 0x89, 0x1A, 0xD4, 0x57, 0xBF, 0x4D, 0xA5, 0x49, 0x90, 0xFA, 0x84, 0xA2,
                0xAC, 0xB1, 0x48, 0xA2,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_1(
                    &raw const (*ptr).value,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_scheduler_lookup_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32U32>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_proxy_proxies_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0x1D, 0x88, 0x5D, 0xCF, 0xB2, 0x77, 0xF1, 0x85, 0xF2, 0xD8, 0xE6, 0x2A,
                0x5F, 0x29, 0x0C, 0x85,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_proxies_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleProxyDefinitionCursorTaoBalance>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_616(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_616(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_announcements_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0xA2, 0x0A, 0x5B, 0x2F, 0x6B, 0x19, 0xA8, 0x8C, 0xF2, 0x2A, 0x45, 0xD8,
                0x69, 0xC2, 0xBC, 0x1B,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_announcements_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleAnnouncementCursorTaoBalance>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_620(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_620(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_announcement_valid_from_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0x27, 0x89, 0xFA, 0x2D, 0x9E, 0xCE, 0x5B, 0x39, 0xD9, 0x0C, 0xAF, 0x60,
                0xBF, 0x1E, 0x7E, 0x78,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_announcement_valid_from_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_last_call_result_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0x41, 0x9E, 0xCF, 0xC7, 0x3E, 0x23, 0xBF, 0x9E, 0x98, 0x55, 0x14, 0x8D,
                0x02, 0x7F, 0x4D, 0x21,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_last_call_result_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorResultUnitDispatchError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_48(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_48(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_real_pays_fee_consent_v1_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyRealPaysFeeConsentV1Key>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0x57, 0xB0, 0xA8, 0xCF, 0xCF, 0x87, 0xDB, 0xBF, 0xE0, 0xD8, 0x1F, 0x9D,
                0xCA, 0x75, 0xEA, 0x34,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_proxy_real_pays_fee_consent_v1_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_timelocked_index_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xB8, 0x98, 0x91, 0xF7, 0x70, 0x1C, 0x74, 0x22, 0x0A, 0x38, 0xFB, 0xC5,
                0xC6, 0xB2, 0xF5, 0x48,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_timelocked_index_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidAccountId32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_625(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_625(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_targets_of_encode(
    key: Option<
        core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelMechanismTargetsOfKey>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xA9, 0x23, 0xF6, 0x8D, 0xAF, 0x68, 0x73, 0xD0, 0x8A, 0x51, 0x75, 0xF9,
                0x15, 0xA1, 0x81, 0x8C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_targets_of_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_timelocked_index_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelTimelockedIndexKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xEA, 0x35, 0x7F, 0xA0, 0x1E, 0x8F, 0xC0, 0x58, 0x9D, 0x83, 0xEF, 0x10,
                0x17, 0x56, 0x8D, 0x61,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_timelocked_index_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_targets_of_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelTargetsOfKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x06, 0x2A, 0x8A, 0x78, 0xA3, 0xA2, 0xE5, 0xF2, 0x5C, 0x0A, 0xC0, 0x2A,
                0xC7, 0x25, 0x7E, 0xF9,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_targets_of_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_commitment_of_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelCommitmentOfKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x9C, 0x5C, 0x69, 0xA0, 0x27, 0x5B, 0x35, 0x57, 0x14, 0x83, 0x63, 0x74,
                0x1C, 0x65, 0x60, 0xCA,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_commitment_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRegistration>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_631(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_631(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_revealed_commitments_encode(
    key: Option<
        core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelRevealedCommitmentsKey>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x8F, 0xE0, 0xC2, 0x61, 0x38, 0xEF, 0x34, 0x67, 0xFD, 0xA7, 0xDB, 0x5C,
                0x1A, 0xBF, 0x04, 0xA8,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_revealed_commitments_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytesU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_632(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_632(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_used_space_of_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelUsedSpaceOfKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x00, 0xAF, 0xBA, 0xF8, 0x9F, 0x55, 0x6B, 0x0B, 0x41, 0xEF, 0x1D, 0x58,
                0x5D, 0x18, 0xB9, 0x8B,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_used_space_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorUsageTracker>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_634(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_634(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_last_commitment_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelLastCommitmentKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xAF, 0xAE, 0xCC, 0x64, 0x9D, 0xCD, 0x70, 0x9A, 0x5A, 0x47, 0xA2, 0x63,
                0xA2, 0x56, 0x15, 0xA2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_last_commitment_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_reserve_payer_of_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelReservePayerOfKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x08, 0x46, 0x94, 0x4D, 0x47, 0xDB, 0xFE, 0xC6, 0x48, 0xE7, 0x63, 0xF7,
                0x32, 0xEF, 0x69, 0x26,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_45(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_2(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_reserve_payer_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_swap_pending_hotkeys_encode(
    key: Option<
        core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelSwapPendingHotkeysKey>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x84, 0x0A, 0x62, 0xFC, 0xD2, 0x6C, 0xCF, 0xC5, 0x0C, 0x03, 0xC0, 0x2B,
                0x3F, 0xCA, 0xAA, 0xB7,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_swap_pending_hotkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_swap_origins_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelSwapOriginsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x80, 0x70, 0xAF, 0xC6, 0xF3, 0xA5, 0xED, 0x62, 0x3B, 0xF9, 0x6D, 0xF1,
                0x40, 0xCA, 0x2E, 0x33,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_swap_origins_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_timelock_reveal_cursor_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xF2, 0x8D, 0x18, 0x4C, 0x7F, 0x69, 0xFF, 0x8A, 0x33, 0xC6, 0x4F, 0x9B,
                0x08, 0x32, 0x87, 0xCA,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_timelock_reveal_cursor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_15(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_15(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_commit_burn_config_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidStorageIndexU8>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x8E, 0x60, 0x11, 0x9D, 0x5F, 0xB7, 0x11, 0xD8, 0x74, 0x9D, 0x63, 0x5A,
                0x1F, 0xE1, 0xBF, 0x95,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_635(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_commit_burn_config_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitBurnParameters>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_636(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_636(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_commit_burn_sequence_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidStorageIndexU8>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x5A, 0x45, 0xA1, 0xC6, 0x9E, 0x16, 0x29, 0x9B, 0x7F, 0x0B, 0xDB, 0x3B,
                0x72, 0x05, 0x50, 0x73,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_635(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_commit_burn_sequence_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_purge_pending_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xC0, 0x14, 0xCF, 0x3A, 0xF0, 0xEE, 0x68, 0x69, 0x2E, 0x75, 0x85, 0xF0,
                0x85, 0xB9, 0x8C, 0x0F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_purge_pending_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_purge_queue_encode(
    key: Option<
        core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelMechanismPurgeQueueKey>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x55, 0xBF, 0x95, 0xDB, 0x4E, 0xBA, 0x34, 0x80, 0xD7, 0xAC, 0x95, 0xCF,
                0x35, 0x5A, 0x43, 0x7C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_80(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_purge_queue_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_rows_drained_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidMechId>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xA6, 0xE6, 0x0A, 0x9A, 0x42, 0xDD, 0xF8, 0xCD, 0x2B, 0xB8, 0x58, 0x31,
                0x31, 0xA0, 0x2C, 0xB2,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_582(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_rows_drained_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_config_purge_cursor_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidMechId>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x70, 0xA4, 0xD0, 0x63, 0x01, 0x98, 0x7A, 0x4A, 0x45, 0x69, 0x53, 0xF5,
                0xA8, 0xF0, 0xA0, 0x82,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_582(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_mechanism_config_purge_cursor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_netuid_purge_mechanism_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x54, 0x94, 0xFB, 0x18, 0xC8, 0x0A, 0x9C, 0x10, 0x9D, 0xB6, 0x04, 0xDE,
                0xDD, 0x7E, 0xA0, 0x69,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_netuid_purge_mechanism_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMechId>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_80(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_80(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_neuron_purge_queue_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsChannelNeuronPurgeQueueKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x54, 0x7A, 0xC8, 0xDA, 0x79, 0x14, 0xE9, 0xCD, 0x48, 0x21, 0x8F, 0xA3,
                0x0B, 0x0D, 0xE5, 0x3A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_channel_neuron_purge_queue_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_timelock_reveal_cursor_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x60, 0x69, 0xF2, 0x34, 0x1B, 0x15, 0xF5, 0x58, 0x22, 0x20, 0x57, 0xF2,
                0xA3, 0x7C, 0xEB, 0x88,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_timelock_reveal_cursor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidAccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_497(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_497(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_commitment_of_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsCommitmentOfKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x41, 0x9A, 0x60, 0xAE, 0x8B, 0x01, 0xE6, 0xDC, 0xAE, 0xBD, 0x73, 0x17,
                0xE4, 0x3C, 0x69, 0xBF,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_commitment_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRegistration>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_631(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_631(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_last_commitment_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsLastCommitmentKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x12, 0xE8, 0x7F, 0x5E, 0xB6, 0xC9, 0x57, 0x41, 0x8D, 0x3A, 0x44, 0xE4,
                0x80, 0x9A, 0x0E, 0xBC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_last_commitment_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_last_bonds_reset_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsLastBondsResetKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0xF3, 0xDB, 0x48, 0x3B, 0x19, 0x54, 0x17, 0x9E, 0x41, 0x33, 0xD2, 0x85,
                0x33, 0xA9, 0xFC, 0x16,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_last_bonds_reset_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_revealed_commitments_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsRevealedCommitmentsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x90, 0x55, 0xA2, 0xCF, 0xFD, 0x4B, 0x29, 0x6F, 0x38, 0xF2, 0xDE, 0x8D,
                0x9B, 0x33, 0x3C, 0xAB,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_revealed_commitments_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytesU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_632(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_632(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_used_space_of_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCommitmentsUsedSpaceOfKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x60, 0x18, 0x50, 0xE0, 0x40, 0x64, 0x00, 0xE5, 0x6F, 0xC1, 0x67, 0x2D,
                0xD2, 0xC7, 0xBA, 0x26,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_used_space_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorUsageTracker>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_634(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_634(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_max_space_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A,
                0xC2, 0x87, 0x19, 0xA2, 0xFE, 0x4F, 0x4D, 0x3A, 0xA7, 0x39, 0xA6, 0x53, 0xED, 0xFF,
                0x34, 0xE7, 0xF3, 0xAE,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_commitments_max_space_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_hashed_accounts_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0x49, 0x13, 0x2E, 0x77, 0x8B, 0x2F, 0xAB, 0xEE, 0x5E, 0xBE, 0xD9, 0x46,
                0x9A, 0x95, 0x61, 0xDA,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_hashed_accounts_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_aura_from_slot_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0x81, 0xD6, 0xFD, 0x35, 0xEA, 0xC6, 0x81, 0x97, 0x1D, 0xB6, 0x2E, 0xBA,
                0x6A, 0xE5, 0x68, 0xF3,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_aura_from_slot_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSlot>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_grandpa_from_set_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0xF5, 0xA9, 0x15, 0x71, 0xDA, 0x23, 0x5D, 0x9E, 0xC7, 0x3A, 0xDD, 0xB5,
                0x07, 0x57, 0xB0, 0xA0,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_grandpa_from_set_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_authority_account_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorPqAuthorityId>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0x45, 0x59, 0xC5, 0xEF, 0x51, 0x59, 0x3B, 0x9D, 0x0D, 0x22, 0x54, 0x01,
                0xD6, 0x7D, 0x87, 0x27,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_36(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_authority_account_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_authority_registrations_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0x36, 0x5E, 0x23, 0xFF, 0x64, 0xC9, 0xCA, 0x93, 0x74, 0x9F, 0xDC, 0x60,
                0x25, 0x45, 0xD8, 0xBC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_authority_registrations_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPqAuthorityRegistrationCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_638(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_638(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_previous_activation_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0xCB, 0xF1, 0x29, 0x7F, 0xFC, 0xC6, 0xCD, 0x80, 0x8B, 0xBD, 0x2F, 0xD3,
                0xC3, 0x8C, 0xAD, 0x9D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pq_previous_activation_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleOptSlotOptU64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_641(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_641(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pending_aura_accounts_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0x64, 0xC2, 0x21, 0x85, 0x81, 0x65, 0xB6, 0xE5, 0x23, 0x4B, 0xCD, 0x37,
                0x46, 0x46, 0x93, 0x41,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pending_aura_accounts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleSlotTuplePqAuthorityIdAccountId32Cursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_643(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_643(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pending_grandpa_rotation_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0xEC, 0x8A, 0x0A, 0x45, 0x39, 0x2B, 0xAF, 0xCE, 0x4A, 0x83, 0x20, 0x38,
                0x4C, 0xFD, 0x1C, 0x75,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_pending_grandpa_rotation_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleU32TuplePqAuthorityIdU64CursorBool>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_647(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_647(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_precompile_enable_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorPrecompileEnum>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0xFA, 0x36, 0x15, 0x30, 0xE7, 0x01, 0x2D, 0x5E, 0xD1, 0x67, 0x97, 0xD4,
                0xEC, 0x64, 0x92, 0x75,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_97(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_admin_utils_precompile_enable_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_safe_mode_entered_until_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xF3, 0x5B, 0x44, 0x95, 0x1B, 0x86, 0x06, 0x9D, 0x92, 0x73, 0xA9, 0x61, 0xF1, 0xE3,
                0xFB, 0xEB, 0x1F, 0xD1, 0xAE, 0x5C, 0x7C, 0x15, 0x44, 0x3B, 0xED, 0xF0, 0x31, 0x1E,
                0x15, 0x1A, 0x2A, 0x4A,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_safe_mode_entered_until_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_safe_mode_deposits_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorSafeModeDepositsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xF3, 0x5B, 0x44, 0x95, 0x1B, 0x86, 0x06, 0x9D, 0x92, 0x73, 0xA9, 0x61, 0xF1, 0xE3,
                0xFB, 0xEB, 0x74, 0xA6, 0x14, 0xDB, 0x80, 0x21, 0xC6, 0xBD, 0x0A, 0x02, 0x8A, 0xAF,
                0xDF, 0x29, 0xDD, 0x08,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_safe_mode_deposits_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_pending_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24,
                0x1E, 0x25, 0xF3, 0xA6, 0x12, 0xD5, 0x3A, 0xF4, 0xD3, 0xE1, 0x43, 0x69, 0xF0, 0x2B,
                0x54, 0xC7, 0xCA, 0x4F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_pending_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorTupleTransactionV3ViewTransactionStatusReceiptV4,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_651(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_651(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_counter_for_pending_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24,
                0x1E, 0x25, 0xB6, 0xC6, 0x18, 0x46, 0xD8, 0x7D, 0x45, 0x5A, 0x92, 0xDE, 0x07, 0xF4,
                0xCE, 0x34, 0xC1, 0x60,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_counter_for_pending_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_current_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24,
                0x1E, 0x25, 0xC8, 0xC1, 0x56, 0xF8, 0x16, 0x4E, 0x04, 0x65, 0xC7, 0x4B, 0x89, 0x72,
                0xEA, 0x68, 0xB4, 0xB3,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_current_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumBlock>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_659(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_659(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_current_receipts_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24,
                0x1E, 0x25, 0xB1, 0xEF, 0x0B, 0x10, 0x89, 0x28, 0xF2, 0xA3, 0xC1, 0x49, 0x72, 0x8B,
                0xBD, 0x19, 0xFB, 0x48,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_current_receipts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorReceiptV4Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_664(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_664(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_current_transaction_statuses_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24,
                0x1E, 0x25, 0x82, 0xFB, 0xCE, 0x23, 0x62, 0x36, 0xC6, 0x3B, 0x34, 0x35, 0x10, 0x52,
                0xF9, 0x6F, 0x67, 0x51,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_current_transaction_statuses_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionStatusCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_665(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_665(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_block_hash_encode(
    key: Option<core::ptr::NonNull<bittensor_c::scale::U256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24,
                0x1E, 0x25, 0xA4, 0x47, 0x04, 0xB5, 0x68, 0xD2, 0x16, 0x67, 0x35, 0x6A, 0x5A, 0x05,
                0x0C, 0x11, 0x87, 0x46,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_114(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_ethereum_block_hash_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_14(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_14(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_codes_encode(
    key: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5,
                0xA1, 0x46, 0xEA, 0x70, 0xF5, 0x3D, 0x5A, 0x33, 0x06, 0xCE, 0x02, 0xAA, 0xF9, 0x70,
                0x49, 0xCF, 0x18, 0x1A,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_codes_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_15(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_15(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_codes_metadata_encode(
    key: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5,
                0xA1, 0x46, 0xCB, 0x5F, 0x00, 0x6A, 0x99, 0xFD, 0x48, 0xA3, 0xB9, 0xF7, 0xBA, 0x44,
                0x15, 0xE5, 0x54, 0x3C,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_codes_metadata_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCodeMetadata>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_667(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_667(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_storages_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorEvmAccountStoragesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5,
                0xA1, 0x46, 0xAB, 0x11, 0x60, 0x47, 0x1B, 0x14, 0x18, 0x77, 0x92, 0x39, 0xBA, 0x8E,
                0x2B, 0x84, 0x7E, 0x42,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_14(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_storages_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_14(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_14(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_whitelisted_creators_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5,
                0xA1, 0x46, 0x5B, 0x92, 0xF6, 0x21, 0xAA, 0xEE, 0x5A, 0x6C, 0x22, 0x51, 0xBE, 0xDE,
                0x7B, 0x17, 0xAE, 0xFB,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_whitelisted_creators_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorH160Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_388(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_388(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_disable_whitelist_check_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5,
                0xA1, 0x46, 0xCA, 0xF9, 0x52, 0x74, 0xA6, 0x39, 0x09, 0x5F, 0xE6, 0x9F, 0xE6, 0xB5,
                0xDF, 0x1F, 0x1B, 0x2E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_disable_whitelist_check_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_nonces_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5,
                0xA1, 0x46, 0xB1, 0x1D, 0xE1, 0xD6, 0xCC, 0x73, 0xBC, 0x46, 0x1E, 0xE6, 0x9F, 0xDA,
                0xCF, 0x0D, 0x48, 0xBC,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_account_nonces_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_chain_id_chain_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x0F, 0x63, 0x42, 0xBE, 0x23, 0x14, 0x8B, 0x1F, 0xEC, 0xB2, 0x83, 0x22, 0xDC, 0xB3,
                0x0A, 0xEF, 0xD8, 0xB4, 0x51, 0x9D, 0x4A, 0xCE, 0xB8, 0x07, 0x3D, 0xBA, 0xFF, 0xDE,
                0x1E, 0xEF, 0x0D, 0x79,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_evm_chain_id_chain_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_base_fee_base_fee_per_gas_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xC1, 0xFE, 0xF3, 0xB7, 0x20, 0x7C, 0x11, 0xA5, 0x2D, 0xF1, 0x3C, 0x12, 0x88, 0x4E,
                0x77, 0x26, 0x38, 0x64, 0xAD, 0xE2, 0x43, 0xC6, 0x42, 0x79, 0x3E, 0xBC, 0xFE, 0x9E,
                0x16, 0xF4, 0x54, 0xCA,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_base_fee_base_fee_per_gas_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::scale::U256>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_base_fee_elasticity_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xC1, 0xFE, 0xF3, 0xB7, 0x20, 0x7C, 0x11, 0xA5, 0x2D, 0xF1, 0x3C, 0x12, 0x88, 0x4E,
                0x77, 0x26, 0x09, 0xBC, 0x3A, 0x1E, 0x53, 0x2C, 0x9C, 0xB8, 0x5D, 0x57, 0xFE, 0xED,
                0x02, 0xCB, 0xFF, 0x8E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_base_fee_elasticity_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPermill>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_116(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_116(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_beacon_config_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B,
                0x1E, 0x05, 0x08, 0x19, 0x4C, 0xD5, 0xE8, 0x31, 0x70, 0xF4, 0xEB, 0x38, 0x04, 0x3B,
                0x57, 0x70, 0xAA, 0x61,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_beacon_config_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBeaconConfiguration>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_403(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_403(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_has_migration_run_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B,
                0x1E, 0x05, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_612(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_has_migration_run_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_pulses_encode(
    key: Option<core::ptr::NonNull<u64>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B,
                0x1E, 0x05, 0x0D, 0x8E, 0x70, 0xFD, 0x32, 0xBF, 0xB1, 0x63, 0x97, 0x03, 0xF9, 0xA2,
                0x3D, 0x15, 0xB1, 0x5E,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_7(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_pulses_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPulse>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_394(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_394(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_last_stored_round_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B,
                0x1E, 0x05, 0x08, 0x7F, 0x3D, 0xD6, 0xE0, 0xCE, 0xDE, 0xD0, 0xE3, 0x88, 0xDD, 0x34,
                0xF8, 0x10, 0xA7, 0x3D,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_last_stored_round_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_oldest_stored_round_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B,
                0x1E, 0x05, 0xBC, 0x30, 0x94, 0x70, 0x83, 0xDC, 0x3A, 0x2C, 0xB9, 0xEB, 0x93, 0xB9,
                0xDB, 0x7C, 0x6F, 0xBD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_oldest_stored_round_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_next_unsigned_at_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B,
                0x1E, 0x05, 0x49, 0x75, 0x59, 0x1B, 0x7D, 0x2A, 0x09, 0xCD, 0xE4, 0xF1, 0xB1, 0xD9,
                0x45, 0x32, 0x04, 0x66,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_drand_next_unsigned_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_crowdloans_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0xA2, 0xCB, 0x00, 0x9A, 0x4B, 0x2E, 0x5C, 0x08, 0x8B, 0xA7, 0xEF, 0x19,
                0x6E, 0xD5, 0x02, 0x06,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_crowdloans_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_671(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_671(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_next_crowdloan_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0x61, 0xD5, 0xAA, 0x74, 0x8B, 0xA0, 0x47, 0x4D, 0x9C, 0x1F, 0x5C, 0xEC,
                0x64, 0xE0, 0xE4, 0x99,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_next_crowdloan_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_contributions_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorCrowdloanContributionsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0x4A, 0x14, 0xCB, 0xA4, 0x84, 0x67, 0x29, 0x10, 0xBD, 0xA1, 0xDE, 0x48,
                0xA2, 0xC7, 0x23, 0x27,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_contributions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_max_contributions_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0xE4, 0x8A, 0x32, 0x57, 0x13, 0xCE, 0x0E, 0x8C, 0xF9, 0xE9, 0xD9, 0x94,
                0x21, 0xEB, 0x01, 0x4F,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_max_contributions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_current_crowdloan_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0x5D, 0x6D, 0x50, 0xE9, 0x1E, 0x6F, 0xD9, 0xE0, 0x85, 0x6B, 0x65, 0xC3,
                0xB6, 0xEA, 0x7C, 0x22,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_current_crowdloan_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_has_migration_run_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_612(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_has_migration_run_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_preimage_owned_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C,
                0xD8, 0x02, 0xC2, 0x6C, 0xB7, 0xD7, 0xDF, 0x4C, 0x84, 0x36, 0x36, 0x63, 0xDE, 0x4F,
                0x32, 0x55, 0x4A, 0x86,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_crowdloan_preimage_owned_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_default_fee_rate_store_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0x66, 0xCF, 0x80, 0x18, 0xDA, 0x04, 0x08, 0xA2, 0x6A, 0xD6, 0x17, 0x5D,
                0x76, 0x15, 0x54, 0x36,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_default_fee_rate_store_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_fee_rate_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0x9E, 0x11, 0x0C, 0x29, 0x10, 0x62, 0xE3, 0xD2, 0x2E, 0x10, 0xEC, 0x17,
                0xC4, 0xE8, 0x3E, 0xBD,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_fee_rate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u16>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_43(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_43(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_swap_balancer_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0x81, 0x29, 0xC0, 0x0C, 0x7F, 0x7D, 0xC3, 0x24, 0x2D, 0x3D, 0xF9, 0xCA,
                0x23, 0x38, 0xDC, 0x9A,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_swap_balancer_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBalancer>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_674(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_674(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_pal_swap_initialized_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0xBA, 0xEA, 0x60, 0xD8, 0x78, 0x1A, 0x93, 0xA4, 0x95, 0x9E, 0x27, 0x7D,
                0xF7, 0x54, 0x1A, 0x24,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_pal_swap_initialized_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_balancer_tao_reservoir_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0x84, 0xAF, 0x79, 0x15, 0x4D, 0x85, 0x5F, 0xAC, 0x63, 0x2E, 0x03, 0xF2,
                0x2D, 0x3F, 0x0A, 0xA4,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_balancer_tao_reservoir_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_balancer_alpha_reservoir_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0xA2, 0x1F, 0xA3, 0x31, 0x18, 0xF2, 0x74, 0x11, 0x05, 0xFD, 0x57, 0x1C,
                0x0E, 0x95, 0x86, 0xE9,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_balancer_alpha_reservoir_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_has_migration_run_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_612(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_has_migration_run_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_scrap_reservoir_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D,
                0x83, 0x6E, 0xA9, 0x4C, 0xC2, 0xC4, 0x54, 0x09, 0x97, 0x1F, 0x9A, 0xB2, 0x46, 0x2B,
                0xF5, 0x04, 0x57, 0x97,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_swap_scrap_reservoir_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_pristine_code_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x4D, 0x6C, 0x2B, 0x03, 0xB9, 0x00, 0x28, 0xF3, 0xBF, 0x40, 0x7E, 0xB4,
                0x33, 0xE9, 0x63, 0x89,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_pristine_code_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_678(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_678(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_code_info_of_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x08, 0x36, 0x29, 0x95, 0x83, 0x41, 0x69, 0x88, 0x5D, 0xE7, 0xF4, 0xFD,
                0x67, 0x19, 0x6E, 0x67,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_code_info_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCodeInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_679(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_679(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_nonce_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x71, 0x83, 0x68, 0xA0, 0xAC, 0xE3, 0x6E, 0x2B, 0x1B, 0x8B, 0x6D, 0xBD,
                0x7F, 0x80, 0x93, 0xC0,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_nonce_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_contract_info_of_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x06, 0x0E, 0x99, 0xE5, 0x37, 0x8E, 0x56, 0x25, 0x37, 0xCF, 0x3B, 0xC9,
                0x83, 0xE1, 0x7B, 0x91,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_contract_info_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorContractInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_680(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_680(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_deletion_queue_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x29, 0x16, 0x21, 0x11, 0xAD, 0x19, 0xEF, 0x14, 0x51, 0x55, 0xEE, 0x55,
                0x2A, 0xEF, 0x2D, 0x11,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_deletion_queue_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_612(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_612(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_deletion_queue_counter_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x6C, 0xFF, 0xD4, 0x73, 0xB8, 0x28, 0xDD, 0x9D, 0x09, 0x12, 0xB3, 0x7C,
                0xB2, 0x33, 0x9E, 0x79,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_deletion_queue_counter_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDeletionQueueManager>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_685(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_685(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_migration_in_progress_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC,
                0x55, 0x30, 0x1A, 0xCF, 0x9E, 0x4B, 0x18, 0xCF, 0x3F, 0x07, 0x46, 0x72, 0x43, 0x43,
                0x91, 0x0A, 0xD7, 0x24,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_contracts_migration_in_progress_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_343(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_343(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_current_key_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x33, 0x2A, 0x42, 0xE8, 0x31, 0xA6, 0x79, 0xAA, 0x4C, 0x1B, 0x63, 0xB8,
                0x0F, 0x5E, 0xF4, 0x77,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_current_key_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_418(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_418(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_pending_key_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x2E, 0x93, 0x6F, 0x68, 0xCC, 0xC2, 0x70, 0xA1, 0x15, 0x5B, 0x59, 0x39,
                0x70, 0x41, 0x9E, 0xDD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_pending_key_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_418(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_418(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_next_key_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x9A, 0xB5, 0x0F, 0x1D, 0x24, 0x5F, 0x13, 0x73, 0xB9, 0x5E, 0x2A, 0x96,
                0x5F, 0xA8, 0x83, 0xAC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_next_key_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_418(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_418(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_author_keys_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorPqAuthorityId>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0xE2, 0xAF, 0x03, 0x09, 0x2D, 0x28, 0xF4, 0x41, 0x60, 0x63, 0x29, 0xFA,
                0xE0, 0xF7, 0xBD, 0x14,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_36(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_author_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_418(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_418(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_pending_key_expires_at_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0xF1, 0x99, 0x5E, 0xE5, 0xD3, 0xA7, 0x9D, 0xD4, 0xF8, 0x57, 0x6C, 0x9F,
                0x7B, 0x2A, 0x4F, 0x52,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_pending_key_expires_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_next_key_expires_at_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x6A, 0xE3, 0x11, 0x58, 0xA0, 0xCB, 0x74, 0xF7, 0x70, 0x75, 0xB3, 0x75,
                0x27, 0xB0, 0x4F, 0x57,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_next_key_expires_at_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_last_announced_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x31, 0x32, 0x40, 0xB5, 0x06, 0xF3, 0xF7, 0x1B, 0x7A, 0x80, 0x6E, 0xA4,
                0x5C, 0x95, 0x9E, 0x26,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_last_announced_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_has_migration_run_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_612(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_has_migration_run_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_max_pending_extrinsics_limit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0xB2, 0xB7, 0xAB, 0xDF, 0x83, 0xB4, 0x17, 0xD9, 0x57, 0x9E, 0xC7, 0x49,
                0xBF, 0x5C, 0xA6, 0x65,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_max_pending_extrinsics_limit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_extrinsic_lifetime_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0xFD, 0x1A, 0x08, 0x21, 0xCF, 0xA2, 0x61, 0xF7, 0x80, 0x96, 0xDF, 0xEB,
                0xC2, 0x2E, 0x24, 0x48,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_extrinsic_lifetime_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_on_initialize_weight_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x0D, 0x8C, 0x98, 0xB0, 0x20, 0xF9, 0x71, 0x47, 0xE3, 0x9F, 0xC6, 0x1C,
                0x22, 0xD9, 0xDC, 0xAD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_on_initialize_weight_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_max_extrinsic_weight_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0xE3, 0xD4, 0x7B, 0x30, 0x1D, 0xB1, 0x53, 0x81, 0xE2, 0x0C, 0x9E, 0x39,
                0x4C, 0x97, 0x2D, 0x0E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_max_extrinsic_weight_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_pending_extrinsics_encode(
    key: Option<core::ptr::NonNull<u32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x84, 0xB2, 0x1B, 0x9C, 0x30, 0xDB, 0x67, 0x60, 0x4B, 0x13, 0x80, 0x71,
                0xBF, 0x3D, 0x3D, 0x9E,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_4(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_pending_extrinsics_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPendingExtrinsic>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_698(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_698(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_counter_for_pending_extrinsics_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x81, 0x73, 0xBB, 0xA2, 0xDF, 0xA2, 0x93, 0x82, 0x52, 0x91, 0x13, 0x6A,
                0xB4, 0x7D, 0x73, 0x65,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_counter_for_pending_extrinsics_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_next_pending_extrinsic_index_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F,
                0xB4, 0x33, 0x54, 0xBC, 0x2E, 0x79, 0x46, 0xCE, 0x56, 0xB7, 0x68, 0xBB, 0x6F, 0x70,
                0x78, 0xF7, 0x2E, 0xE7,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_mev_shield_next_pending_extrinsic_index_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_assets_total_alpha_issuance_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x22, 0x67, 0x5D, 0x5B, 0x0C, 0x6B, 0xB3, 0x5F, 0x89, 0x2F, 0x28, 0xED, 0x2A, 0x46,
                0x2A, 0xFD, 0xA7, 0x75, 0x76, 0x69, 0xC6, 0x22, 0xFB, 0xCF, 0xB4, 0xF6, 0x0A, 0xEC,
                0x18, 0xBC, 0x82, 0x1C,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_assets_total_alpha_issuance_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_assets_alpha_burned_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x22, 0x67, 0x5D, 0x5B, 0x0C, 0x6B, 0xB3, 0x5F, 0x89, 0x2F, 0x28, 0xED, 0x2A, 0x46,
                0x2A, 0xFD, 0xA5, 0x74, 0x7A, 0x0C, 0x54, 0xD7, 0xC3, 0xC3, 0x6F, 0xA9, 0x30, 0xAE,
                0xA9, 0x35, 0xE1, 0x51,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_assets_alpha_burned_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_assets_alpha_recycled_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x22, 0x67, 0x5D, 0x5B, 0x0C, 0x6B, 0xB3, 0x5F, 0x89, 0x2F, 0x28, 0xED, 0x2A, 0x46,
                0x2A, 0xFD, 0x90, 0x7F, 0x8D, 0xF2, 0x49, 0x83, 0x72, 0xEF, 0x43, 0x9C, 0x86, 0x05,
                0x0E, 0x8C, 0xDB, 0xB5,
            ])?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_alpha_assets_alpha_recycled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_44(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_44(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_orders_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6,
                0xEF, 0x2E, 0x02, 0x40, 0xFE, 0xBB, 0x38, 0x18, 0xE8, 0x1C, 0x53, 0xCD, 0x22, 0x16,
                0xCF, 0x0D, 0x36, 0x58,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_orders_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOrderStatus>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_700(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_700(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_approved_orders_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6,
                0xEF, 0x2E, 0x8E, 0x82, 0x64, 0x1D, 0xF7, 0x08, 0x2A, 0x13, 0xB2, 0xCB, 0xF0, 0x9F,
                0x9C, 0xE1, 0x00, 0xB3,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_approved_orders_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountOrderApprovals>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_701(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_701(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_limit_orders_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6,
                0xEF, 0x2E, 0xE7, 0x4C, 0xE0, 0xF7, 0xAD, 0x1C, 0xF0, 0xA3, 0x42, 0xA5, 0xF0, 0xF1,
                0x44, 0x2A, 0xDA, 0xDA,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_limit_orders_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_linked_outputs_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6,
                0xEF, 0x2E, 0xD2, 0x9D, 0x68, 0xB5, 0x33, 0x3B, 0xF2, 0xF6, 0x4B, 0x8E, 0x9B, 0x7F,
                0xE1, 0x92, 0xBA, 0x5C,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_linked_outputs_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLinkedOutput>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_708(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_708(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_has_migration_run_encode(
    key: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6,
                0xEF, 0x2E, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69,
                0x6D, 0xE1, 0x31, 0xC4,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_612(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_limit_orders_has_migration_run_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_hashed_account_registration_deposit_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0xBF, 0xB0, 0x25, 0x13, 0xEB, 0x8E, 0x89, 0xAF, 0xFC, 0xE2, 0x41, 0xE5,
                0x33, 0x87, 0xC8, 0x2E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_hashed_account_registration_deposit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_accounts_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x8E, 0xE7, 0x41, 0x8A, 0x65, 0x31, 0x17, 0x3D, 0x60, 0xD1, 0xF6, 0xA8,
                0x2D, 0x8F, 0x4D, 0x51,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_accounts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountRecord>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_710(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_710(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_evm_aliases_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorHashedAccountsEvmAliasesKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x7F, 0x2C, 0x3D, 0x88, 0x44, 0xCF, 0x5F, 0x80, 0x61, 0xDA, 0xBE, 0x50,
                0x00, 0x0F, 0x60, 0xE2,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_56(
                    &raw const (*ptr).value,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_evm_aliases_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_ml_dsa_accounts_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x63, 0xEC, 0x15, 0xF3, 0x59, 0xDA, 0x65, 0x3F, 0x93, 0xF5, 0xC0, 0x8B,
                0x8E, 0x85, 0x5B, 0x36,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_ml_dsa_accounts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorMlDsaAccountRecord>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_711(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_711(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_registration_sponsor_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x7A, 0x3F, 0x0A, 0xC6, 0x0D, 0x2B, 0x84, 0xF3, 0x22, 0xD2, 0x87, 0x12,
                0xEB, 0x56, 0x7B, 0x9B,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_registration_sponsor_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_derived_authorities_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0xFD, 0xD4, 0xCC, 0x71, 0x8B, 0xD7, 0xC1, 0x57, 0x8E, 0x39, 0xA4, 0x14,
                0x23, 0xC8, 0x20, 0x20,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_derived_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDerivedAuthorityRecord>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_712(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_712(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_verified_derived_pq_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x97, 0x19, 0x59, 0x23, 0x69, 0xB0, 0x2E, 0xEE, 0x2A, 0x00, 0xFE, 0x3F,
                0xAC, 0x6C, 0xE8, 0x9A,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_verified_derived_pq_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_derived_pq_verification_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x04, 0xE0, 0x8F, 0x33, 0x41, 0x73, 0xFA, 0x69, 0xEA, 0xE5, 0x3F, 0xAE,
                0x7C, 0xE9, 0x1A, 0x16,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_derived_pq_verification_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU8OptAccountId32Bool>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_713(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_713(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_stateless_pq_authorities_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78,
                0x91, 0x70, 0x71, 0x55, 0xAB, 0x6D, 0x42, 0x8A, 0xAF, 0xC1, 0xF2, 0xB9, 0x5E, 0x6B,
                0xBB, 0x2D, 0x26, 0x6C,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_hashed_accounts_stateless_pq_authorities_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_key_of_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xA8, 0x95, 0x82, 0xA2, 0x8B, 0x50, 0x7F, 0xE5, 0x93, 0x08, 0xB0, 0x1B,
                0x4B, 0x9A, 0x9B, 0x61,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_key_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBoundPqKey>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_715(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_715(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_key_of_h160_encode(
    key: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0x6C, 0xCA, 0x5B, 0xC5, 0xB9, 0x13, 0xEF, 0xDB, 0x23, 0x46, 0x87, 0xA3,
                0xCA, 0x15, 0x91, 0x8D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_key_of_h160_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBoundPqKey>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_715(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_715(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_of_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xE5, 0x60, 0x04, 0xD3, 0x25, 0x64, 0x36, 0x64, 0xDE, 0x5C, 0x50, 0x00,
                0x5E, 0x34, 0x3A, 0x54,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorKeyCommitment>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_132(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_132(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_of_h160_encode(
    key: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0x1A, 0x1F, 0x6F, 0x6E, 0x23, 0x66, 0x4C, 0x1E, 0xB8, 0xAF, 0x0B, 0x29,
                0x11, 0x85, 0xCF, 0x16,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_of_h160_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorKeyCommitment>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_132(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_132(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_account_of_h160_encode(
    key: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0x56, 0x90, 0x14, 0x73, 0x3B, 0x77, 0x6E, 0xB2, 0x46, 0x0C, 0x46, 0x77,
                0x52, 0x89, 0x7A, 0xD3,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_account_of_h160_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_h160_of_account_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xB0, 0x77, 0x76, 0x6C, 0xE9, 0x5E, 0xC4, 0x7D, 0x08, 0xCB, 0x7C, 0xED,
                0xF0, 0x81, 0xEB, 0xA6,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_pq_commitment_h160_of_account_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_55(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_55(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_commitment_index_repair_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0x9C, 0x50, 0x60, 0x00, 0x24, 0xAA, 0x33, 0xDD, 0x8D, 0x45, 0xBB, 0xE9,
                0x74, 0x60, 0x83, 0xC5,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_commitment_index_repair_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptH160>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_653(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_653(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_binding_h160_of_account_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xB5, 0xC1, 0xD9, 0x7B, 0xEF, 0x0C, 0x49, 0x0A, 0x5B, 0xBD, 0x56, 0x90,
                0x3D, 0xA2, 0xF2, 0x1D,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_binding_h160_of_account_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_55(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_55(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_binding_index_progress_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xF8, 0x3F, 0x5E, 0xB8, 0x16, 0x64, 0x31, 0x38, 0x28, 0x57, 0x71, 0x0E,
                0x7F, 0x22, 0xC0, 0x7F,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_binding_index_progress_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorH160IndexProgress>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_716(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_716(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_ec_frozen_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0x7F, 0x02, 0x9E, 0x75, 0x91, 0xD5, 0xD4, 0x75, 0x07, 0x16, 0x5E, 0x49,
                0xE1, 0xAF, 0x57, 0x95,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_ec_frozen_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrations_this_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xD2, 0xD0, 0x34, 0x53, 0xFB, 0xF7, 0xDC, 0xDD, 0x8F, 0x73, 0xB9, 0x5E,
                0xAA, 0x79, 0x0F, 0xAD,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrations_this_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrations_block_number_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xA5, 0xEF, 0x25, 0x2B, 0x14, 0x4A, 0xBE, 0xAC, 0x55, 0x8F, 0xBC, 0xC0,
                0x1C, 0xBD, 0x42, 0xE9,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrations_block_number_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrated_accounts_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0x60, 0x4D, 0xBD, 0x5B, 0x17, 0x3D, 0x09, 0xDB, 0x7C, 0x12, 0xFD, 0xD3,
                0x5B, 0x75, 0x76, 0x24,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrated_accounts_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrated_h160_encode(
    key: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15,
                0x6C, 0xB6, 0xB5, 0x20, 0x94, 0x97, 0x72, 0x19, 0x18, 0xBB, 0xE0, 0x30, 0x07, 0xDC,
                0x99, 0xD3, 0x63, 0x7B,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_55(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_pq_keys_migrated_h160_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_0(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_0(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_is_shorting_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x65, 0x74, 0xA8, 0xA0, 0xBD, 0x89, 0x82, 0xAD, 0xA1, 0xA8, 0x79, 0x6F,
                0xCA, 0x3A, 0xED, 0x57,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_is_shorting_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_is_longing_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x1D, 0x8D, 0x4D, 0x51, 0x6C, 0x29, 0x41, 0xAC, 0x7C, 0xD1, 0xAD, 0x91,
                0x07, 0x25, 0x14, 0xEE,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_is_longing_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_is_buy_longing_enabled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x43, 0x49, 0xF1, 0x85, 0x6D, 0x36, 0x2A, 0xF6, 0xAE, 0x8F, 0xF2, 0xFA,
                0xB6, 0xA2, 0x32, 0xD8,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_is_buy_longing_enabled_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_10(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_10(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_funding_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x4A, 0x07, 0xBF, 0x88, 0x84, 0xEF, 0x41, 0xE8, 0xF5, 0x99, 0xFF, 0x73,
                0x82, 0x6E, 0x94, 0xE8,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_funding_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorShortKind>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_139(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_139(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_yield_per_root_proportion_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x9C, 0xB7, 0xFA, 0xCA, 0xCE, 0xF4, 0xD3, 0x0D, 0x96, 0x8E, 0x1F, 0x9E,
                0xCA, 0xDD, 0x25, 0x6E,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_yield_per_root_proportion_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_yield_per_root_proportion_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x2C, 0x16, 0x1D, 0x3F, 0x5B, 0x06, 0xE4, 0x0F, 0xAB, 0xB9, 0xA0, 0x75,
                0x52, 0xD8, 0x86, 0x71,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_yield_per_root_proportion_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_params_store_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x93, 0x9F, 0x47, 0xE8, 0xA4, 0xEC, 0x68, 0x0A, 0xBC, 0xFC, 0xEC, 0xC2,
                0xA0, 0x66, 0x0D, 0xF1,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_params_store_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorShortParams>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_136(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_136(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_params_store_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xFE, 0x01, 0x11, 0x2B, 0x97, 0xB5, 0xE5, 0xEA, 0xFE, 0xFC, 0x89, 0x4F,
                0xEF, 0x41, 0xD4, 0x72,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_params_store_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLongParams>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_138(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_138(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_lending_params_store_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xFA, 0x22, 0x16, 0x36, 0x65, 0x27, 0x70, 0xDE, 0x8B, 0xBB, 0x03, 0xC9,
                0x7E, 0x7D, 0x9D, 0xC9,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_lending_params_store_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingParams>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_137(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_137(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_positions_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingPositionsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x9A, 0x4E, 0xA0, 0x59, 0x3D, 0x7F, 0x97, 0x32, 0x3D, 0x94, 0x7A, 0x42,
                0xBC, 0x6C, 0x26, 0x39,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_positions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPosition>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_718(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_718(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_flow_opened_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingShortFlowOpenedKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xA3, 0xE0, 0xCD, 0x74, 0x82, 0x21, 0xC6, 0x6E, 0x62, 0x09, 0x81, 0x0A,
                0x6D, 0x82, 0x51, 0xD6,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_flow_opened_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_flow_opened_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingLongFlowOpenedKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x46, 0x5C, 0x57, 0xA4, 0xDB, 0x3C, 0x04, 0xA4, 0x43, 0x6D, 0xB4, 0xF7,
                0x16, 0xDF, 0x74, 0x6A,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_flow_opened_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_root_collateral_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingShortRootCollateralKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x21, 0x88, 0x5A, 0x54, 0x39, 0xBD, 0x7D, 0x72, 0x12, 0x30, 0xC2, 0xE8,
                0x20, 0x2A, 0x5D, 0xBC,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_root_collateral_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorShortRootLock>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_721(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_721(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_root_stake_locked_total_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingRootStakeLockedTotalKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x21, 0xE6, 0x4B, 0x6C, 0xF9, 0xE9, 0xC3, 0x58, 0x82, 0x3F, 0x73, 0x81,
                0x24, 0x67, 0x67, 0xA2,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_root_stake_locked_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_coldkey_root_stake_locked_total_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x91, 0x88, 0x54, 0x6A, 0x29, 0x47, 0xF0, 0xEF, 0x93, 0x37, 0xE5, 0x7B,
                0x31, 0xF9, 0x95, 0x8C,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_coldkey_root_stake_locked_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_holder_hotkey_use_count_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingHolderHotkeyUseCountKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x7C, 0x0E, 0xE8, 0xA0, 0xB8, 0x1E, 0x51, 0xAD, 0xF2, 0xE8, 0xDF, 0xA2,
                0x8F, 0x50, 0x43, 0xCD,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_holder_hotkey_use_count_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_positions_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingLongPositionsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x24, 0xBB, 0x89, 0x18, 0x57, 0x12, 0x15, 0x20, 0xC8, 0x25, 0xE2, 0xD8,
                0x72, 0xF7, 0x1C, 0x52,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_positions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLongPosition>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_722(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_722(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_buy_long_positions_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingBuyLongPositionsKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xD4, 0xC4, 0x2A, 0x86, 0x29, 0xF4, 0x9B, 0x7A, 0x97, 0x27, 0x9E, 0xD1,
                0xF3, 0x8D, 0xCD, 0x3C,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_buy_long_positions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLongPosition>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_722(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_722(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_buy_long_locked_collateral_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingBuyLongLockedCollateralKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xAD, 0xCD, 0x97, 0x74, 0x19, 0xDE, 0x99, 0x8F, 0x4D, 0x06, 0xB0, 0x02,
                0x09, 0x2A, 0x45, 0x60,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_buy_long_locked_collateral_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32LockState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_725(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_725(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_max_positions_per_holder_store_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xC3, 0xE0, 0x8D, 0x2F, 0x0B, 0xCE, 0x6C, 0xE8, 0xD4, 0x0F, 0x1B, 0x63,
                0x23, 0xD6, 0x1C, 0xA4,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_max_positions_per_holder_store_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_holder_positions_encode(
    key: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xC1, 0x2F, 0x43, 0x90, 0x4A, 0xDA, 0xE6, 0x96, 0x5E, 0xC4, 0x0B, 0xEA,
                0x1B, 0xDE, 0x54, 0xF7,
            ])?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_holder_positions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleSideNetUidCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_726(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_726(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_total_positions_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xFE, 0xD6, 0x5B, 0x36, 0xF1, 0x5C, 0x97, 0x9B, 0xB6, 0x8C, 0x20, 0x29,
                0x30, 0x22, 0xF2, 0xDC,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_total_positions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u32>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_4(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_4(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_opens_in_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x6A, 0x8F, 0x2D, 0x32, 0x23, 0x86, 0x38, 0xD0, 0x04, 0x71, 0x14, 0x2C,
                0x13, 0xDF, 0x62, 0x51,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_opens_in_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32U32>>,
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
pub unsafe extern "C" fn bt_subtensor_storage_lending_synthetic_outstanding_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x82, 0x77, 0x87, 0xF2, 0x61, 0xE9, 0x14, 0x71, 0x39, 0xFA, 0x2C, 0xAD,
                0x5F, 0x3F, 0x04, 0x30,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_synthetic_outstanding_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_settle_price_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x92, 0x51, 0x54, 0x2B, 0x06, 0x4D, 0x0C, 0x71, 0x82, 0xBB, 0xDA, 0x65,
                0xF2, 0xBB, 0xC2, 0xC1,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_settle_price_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_settle_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xAD, 0x6B, 0x04, 0xE1, 0x03, 0x1B, 0xF7, 0x25, 0xF2, 0xC6, 0xEE, 0x4F,
                0x29, 0xFC, 0x5C, 0xED,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_settle_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_slow_price_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x91, 0x31, 0x6F, 0xAA, 0x0A, 0xD2, 0xEA, 0x6D, 0x8A, 0xDB, 0xBE, 0x08,
                0xFF, 0x28, 0xA2, 0x79,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_slow_price_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubstrateFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_59(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_59(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_residual_alpha_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x3B, 0xD2, 0xDA, 0x04, 0xA9, 0x4B, 0xEB, 0x32, 0x9E, 0x0A, 0x93, 0xF0,
                0xEB, 0x36, 0xA1, 0x92,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_residual_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_proceeds_total_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x1E, 0x65, 0x01, 0xA2, 0x85, 0x99, 0xEE, 0xAE, 0x95, 0xE9, 0xA7, 0xBD,
                0xBB, 0xB5, 0xC3, 0x6F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_proceeds_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_cap_principal_total_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x23, 0xD6, 0xDF, 0xA2, 0xAD, 0xF4, 0xFD, 0xDE, 0x9E, 0x1C, 0x94, 0xA7,
                0x44, 0xE5, 0x30, 0xFD,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_cap_principal_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_lift_total_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xF7, 0x12, 0xEB, 0x96, 0xAA, 0x95, 0x56, 0x0C, 0xD9, 0x6C, 0x9D, 0x20,
                0x35, 0x38, 0x8C, 0x5D,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_lift_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_closed_counted_this_block_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x40, 0x6D, 0xCF, 0x11, 0x11, 0xBC, 0xB8, 0x14, 0x05, 0xE7, 0xBA, 0x32,
                0xEB, 0xD8, 0xC7, 0xE3,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_short_closed_counted_this_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_lift_total_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x17, 0xEF, 0x96, 0x91, 0x7B, 0x29, 0xCC, 0xF5, 0x1F, 0x55, 0x20, 0xD9,
                0xC6, 0x75, 0xBF, 0xFF,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_lift_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_collateral_total_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x4B, 0x25, 0x78, 0xC0, 0x4E, 0x8F, 0x78, 0x9D, 0xAE, 0x43, 0x4C, 0x05,
                0x86, 0xB0, 0x86, 0xF5,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_long_collateral_total_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<u64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_7(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_7(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_debt_indexes_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0x6D, 0xC6, 0x98, 0x64, 0x7C, 0x68, 0xE3, 0x3A, 0x5E, 0x4A, 0x1D, 0xA0,
                0x49, 0x45, 0xAD, 0x28,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_debt_indexes_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDebtIndex>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_730(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_730(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_block_start_pools_encode(
    key: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xDC, 0xBD, 0x4B, 0xEB, 0xC1, 0xF2, 0xE5, 0x3D, 0x1A, 0x02, 0x4A, 0xB0,
                0x95, 0xB7, 0x2E, 0x80,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(ptr, bittensor_metadata::depth::Depth::ROOT, part)
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_block_start_pools_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockStartPool>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_731(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_731(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_schedule_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingScheduleKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xDD, 0x7E, 0xC2, 0x85, 0x45, 0x6A, 0x0F, 0xF6, 0x18, 0xD1, 0xFC, 0xFB,
                0xB5, 0x01, 0xD0, 0x25,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_733(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_160(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_160(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_734(
                    &raw const (*ptr).field_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_schedule_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_schedule_ticket_encode(
    key: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingScheduleTicketKey>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9,
                0x54, 0xEB, 0xCF, 0x20, 0xB7, 0x18, 0x9C, 0xBF, 0xF6, 0x8D, 0xC3, 0x0E, 0x9C, 0x13,
                0x20, 0x13, 0x9F, 0x6F,
            ])?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_733(
                    &raw const (*ptr).field_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(5, sink, |part| {
                crate::encode::encode_type_728(
                    &raw const (*ptr).field_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(6, sink, |part| {
                crate::encode::encode_type_42(
                    &raw const (*ptr).field_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::support::encode_hashed_key(2, sink, |part| {
                crate::encode::encode_type_0(
                    &raw const (*ptr).field_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_lending_schedule_ticket_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytes8Bytes8>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_736(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_736(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_weight_fee_per_ref_time_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5,
                0x8F, 0x89, 0x83, 0xDD, 0xAB, 0xB9, 0xC4, 0x09, 0x64, 0xF0, 0xB0, 0x88, 0x08, 0x59,
                0x47, 0xCB, 0x6E, 0xC0,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_weight_fee_per_ref_time_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerbill>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_425(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_425(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_length_fee_per_byte_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5,
                0x8F, 0x89, 0xC8, 0x7E, 0x21, 0xE7, 0xD9, 0xC4, 0x7A, 0x39, 0x26, 0x4E, 0x8B, 0x59,
                0x64, 0xAB, 0xC3, 0x52,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_length_fee_per_byte_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPerbill>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_425(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_425(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_minimum_fee_multiplier_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5,
                0x8F, 0x89, 0x74, 0x79, 0x7D, 0xED, 0xB6, 0x91, 0xCB, 0xAC, 0x0F, 0x2A, 0x9E, 0xD9,
                0xDF, 0xD8, 0xDF, 0x13,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_minimum_fee_multiplier_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFixedPointFixedU128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_367(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_367(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_coldkey_swap_cost_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5,
                0x8F, 0x89, 0x2E, 0xA9, 0x2D, 0x3D, 0x3A, 0xEC, 0xC6, 0xEC, 0xA6, 0x6A, 0xE7, 0x54,
                0xC1, 0x40, 0x2B, 0x81,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_coldkey_swap_cost_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_hotkey_swap_cost_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            sink.write_bytes(&[
                0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5,
                0x8F, 0x89, 0x9F, 0xC8, 0x6B, 0xFD, 0xF5, 0x46, 0x47, 0x33, 0x33, 0xCF, 0x23, 0x83,
                0x31, 0xBC, 0xD9, 0x56,
            ])?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_storage_transaction_fee_parameters_hotkey_swap_cost_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_6(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_6(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}
