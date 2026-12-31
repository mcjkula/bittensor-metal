//! Runtime API and pallet view function encoders and decoders.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_view_proxy_check_permissions_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyCheckPermissionsInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0xCB, 0xC5, 0x14, 0x88, 0xD9, 0x2A, 0x1A, 0xA7, 0x13, 0x7B, 0x03, 0xBF,
                0xB5, 0x0E, 0xFC, 0x17,
            ])?;
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(
                sub_nn.as_ptr().cast_const(),
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_92(
                &raw const (*ptr).proxy_type,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_view_proxy_check_permissions_decode(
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
pub unsafe extern "C" fn bt_subtensor_view_proxy_is_superset_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyIsSupersetInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            sink.write_bytes(&[
                0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
                0xA3, 0x23, 0x17, 0x14, 0xB0, 0x60, 0x7D, 0x62, 0xAF, 0x0A, 0x3B, 0x3B, 0x0A, 0xD2,
                0xC5, 0xD5, 0x5C, 0x58,
            ])?;
            crate::encode::encode_type_92(
                &raw const (*ptr).to_check,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_92(
                &raw const (*ptr).against,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_view_proxy_is_superset_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_core_version_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_core_version_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRuntimeVersion>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_156(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_156(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_core_execute_block_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorCoreExecuteBlockInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_446(
                &raw const (*ptr).block,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_core_execute_block_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_core_initialize_block_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorCoreInitializeBlockInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_447(
                &raw const (*ptr).header,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_core_initialize_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorExtrinsicInclusionMode>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_738(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_738(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_metadata_metadata_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_metadata_metadata_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOpaqueMetadata>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_739(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_739(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_metadata_metadata_at_version_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorMetadataMetadataAtVersionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_4(
                &raw const (*ptr).version,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_metadata_metadata_at_version_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptOpaqueMetadata>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_740(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_740(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_metadata_metadata_versions_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_metadata_metadata_versions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorU32Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_741(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_741(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_apply_extrinsic_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockBuilderApplyExtrinsicInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_448(
                &raw const (*ptr).extrinsic,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_apply_extrinsic_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorResultResultUnitDispatchErrorTransactionValidityError,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_742(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_742(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_finalize_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_finalize_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSpRuntimeHeaderView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_447(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_447(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_inherent_extrinsics_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockBuilderInherentExtrinsicsInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_746(
                &raw const (*ptr).inherent,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_inherent_extrinsics_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsicCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_470(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_470(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_check_inherents_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBlockBuilderCheckInherentsInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_446(
                &raw const (*ptr).block,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_746(
                &raw const (*ptr).data,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_block_builder_check_inherents_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorCheckInherentsResult>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_750(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_750(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_genesis_builder_build_state_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorGenesisBuilderBuildStateInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_15(
                &raw const (*ptr).json,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_genesis_builder_build_state_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorResultUnitStr>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_751(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_751(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_genesis_builder_get_preset_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorGenesisBuilderGetPresetInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_752(
                &raw const (*ptr).id,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_genesis_builder_get_preset_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_genesis_builder_preset_names_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_genesis_builder_preset_names_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorStrCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_753(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_753(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tagged_transaction_queue_validate_transaction_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTaggedTransactionQueueValidateTransactionInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_754(
                &raw const (*ptr).source,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_448(
                &raw const (*ptr).tx,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_14(
                &raw const (*ptr).block_hash,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tagged_transaction_queue_validate_transaction_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultValidTransactionTransactionValidityError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_755(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_755(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_offchain_worker_api_offchain_worker_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorOffchainWorkerApiOffchainWorkerInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_447(
                &raw const (*ptr).header,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_offchain_worker_api_offchain_worker_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_aura_api_slot_duration_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_aura_api_slot_duration_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSlotDuration>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_757(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_757(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_aura_api_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_aura_api_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorAppSr25519PublicCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_758(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_758(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_consensus_api_pq_aura_from_slot_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_consensus_api_pq_aura_from_slot_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSlot>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_642(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_642(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_consensus_api_pending_aura_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_consensus_api_pending_aura_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptTupleSlotBytesCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_760(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_760(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_consensus_api_aura_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_consensus_api_aura_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBytesCursor>>,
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
pub unsafe extern "C" fn bt_subtensor_api_pq_grandpa_consensus_api_pq_aura_from_slot_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_grandpa_consensus_api_pq_aura_from_slot_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptU64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_202(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_202(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_grandpa_consensus_api_pq_grandpa_from_set_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_grandpa_consensus_api_pq_grandpa_from_set_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptU64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_202(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_202(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_grandpa_consensus_api_pq_grandpa_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_pq_grandpa_consensus_api_pq_grandpa_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTuplePqAuthorityIdU64Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_34(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_34(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_session_keys_generate_session_keys_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSessionKeysGenerateSessionKeysInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_516(
                &raw const (*ptr).seed,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_session_keys_generate_session_keys_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_session_keys_decode_session_keys_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSessionKeysDecodeSessionKeysInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_15(
                &raw const (*ptr).encoded,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_session_keys_decode_session_keys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptTupleBytesKeyTypeIdCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_762(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_762(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_grandpa_authorities_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_grandpa_authorities_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleSpConsensusGrandpaPublicU64Cursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_349(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_349(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_submit_report_equivocation_unsigned_extrinsic_encode(
    input: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorGrandpaApiSubmitReportEquivocationUnsignedExtrinsicInput,
        >,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_165(
                &raw const (*ptr).equivocation_proof,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_766(
                &raw const (*ptr).key_owner_proof,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_submit_report_equivocation_unsigned_extrinsic_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptUnit>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_767(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_767(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_generate_key_ownership_proof_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorGrandpaApiGenerateKeyOwnershipProofInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_7(
                &raw const (*ptr).set_id,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_36(
                &raw const (*ptr).authority_id,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_generate_key_ownership_proof_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptOpaqueValue>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_768(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_768(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_current_set_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_grandpa_api_current_set_id_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_account_nonce_api_account_nonce_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorAccountNonceApiAccountNonceInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_account_nonce_api_account_nonce_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_info_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentApiQueryInfoInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_448(
                &raw const (*ptr).uxt,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_4(
                &raw const (*ptr).len,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRuntimeDispatchInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_769(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_769(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_fee_details_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentApiQueryFeeDetailsInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_448(
                &raw const (*ptr).uxt,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_4(
                &raw const (*ptr).len,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_fee_details_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFeeDetails>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_770(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_770(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_weight_to_fee_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentApiQueryWeightToFeeInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_12(
                &raw const (*ptr).weight,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_weight_to_fee_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_length_to_fee_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentApiQueryLengthToFeeInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_4(
                &raw const (*ptr).length,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_api_query_length_to_fee_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_call_info_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentCallApiQueryCallInfoInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(
                sub_nn.as_ptr().cast_const(),
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_4(
                &raw const (*ptr).len,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_call_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorRuntimeDispatchInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_769(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_769(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_call_fee_details_encode(
    input: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorTransactionPaymentCallApiQueryCallFeeDetailsInput,
        >,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            let sub = (&raw const (*ptr).call).read_unaligned();
            let sub_nn = crate::support::admit_child_ptr(sub, sink)?;
            crate::encode::encode_type_162(
                sub_nn.as_ptr().cast_const(),
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_4(
                &raw const (*ptr).len,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_call_fee_details_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFeeDetails>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_770(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_770(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_weight_to_fee_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentCallApiQueryWeightToFeeInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_12(
                &raw const (*ptr).weight,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_weight_to_fee_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_length_to_fee_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTransactionPaymentCallApiQueryLengthToFeeInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_4(
                &raw const (*ptr).length,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_transaction_payment_call_api_query_length_to_fee_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_chain_id_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_chain_id_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_account_basic_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiAccountBasicInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_55(
                &raw const (*ptr).address,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_account_basic_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasic>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_773(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_773(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_gas_price_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_gas_price_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_account_code_at_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiAccountCodeAtInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_55(
                &raw const (*ptr).address,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_account_code_at_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_author_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_author_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_storage_at_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiStorageAtInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_55(
                &raw const (*ptr).address,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_114(
                &raw const (*ptr).index,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_storage_at_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_call_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiCallInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_55(
                &raw const (*ptr).from,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_55(
                &raw const (*ptr).to,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).data,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_114(
                &raw const (*ptr).value,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_114(
                &raw const (*ptr).gas_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_fee_per_gas,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_385(
                &raw const (*ptr).nonce,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_10(
                &raw const (*ptr).estimate,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_774(
                &raw const (*ptr).access_list,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_775(
                &raw const (*ptr).authorization_list,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_call_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultExecutionInfoV2BytesDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_776(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_776(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_create_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiCreateInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_55(
                &raw const (*ptr).from,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).data,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_114(
                &raw const (*ptr).value,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_114(
                &raw const (*ptr).gas_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_fee_per_gas,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_385(
                &raw const (*ptr).max_priority_fee_per_gas,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_385(
                &raw const (*ptr).nonce,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_10(
                &raw const (*ptr).estimate,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_774(
                &raw const (*ptr).access_list,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_775(
                &raw const (*ptr).authorization_list,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_create_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultExecutionInfoV2H160DispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_781(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_781(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptEthereumBlock>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_783(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_783(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_receipts_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_receipts_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptReceiptV4Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_784(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_784(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_transaction_statuses_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_transaction_statuses_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptTransactionStatusCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_785(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_785(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_all_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_current_all_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleOptEthereumBlockOptReceiptV4CursorOptTransactionStatusCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_786(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_786(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_extrinsic_filter_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiExtrinsicFilterInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_470(
                &raw const (*ptr).xts,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_extrinsic_filter_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionV3ViewCursor>>,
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
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_elasticity_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_elasticity_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptPermill>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_787(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_787(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_gas_limit_multiplier_support_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_gas_limit_multiplier_support_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_pending_block_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorEthereumRuntimeRpcApiPendingBlockInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_470(
                &raw const (*ptr).xts,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_pending_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorTupleOptEthereumBlockOptTransactionStatusCursor,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_788(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_788(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_initialize_pending_block_encode(
    input: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorEthereumRuntimeRpcApiInitializePendingBlockInput,
        >,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_447(
                &raw const (*ptr).header,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_ethereum_runtime_rpc_api_initialize_pending_block_decode(
    encoded: bittensor_c::slice::Slice,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external_unit(encoded, |b| {
            crate::skip::skip_type_49(b, bittensor_metadata::depth::Depth::ROOT)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_convert_transaction_convert_transaction_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorConvertTransactionConvertTransactionInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_370(
                &raw const (*ptr).transaction,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_convert_transaction_convert_transaction_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsic>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_448(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_448(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_call_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsApiCallInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).origin,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).dest,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_6(
                &raw const (*ptr).value,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_152(
                &raw const (*ptr).gas_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_119(
                &raw const (*ptr).storage_deposit_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).input_data,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_call_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorContractResultExecReturnValueDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_789(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_789(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_instantiate_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsApiInstantiateInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).origin,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_6(
                &raw const (*ptr).value,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_152(
                &raw const (*ptr).gas_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_119(
                &raw const (*ptr).storage_deposit_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_796(
                &raw const (*ptr).code,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).data,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).salt,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_instantiate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorContractResultInstantiateReturnValueDispatchError,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_797(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_797(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_upload_code_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsApiUploadCodeInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).origin,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).code,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_119(
                &raw const (*ptr).storage_deposit_limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_415(
                &raw const (*ptr).determinism,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_upload_code_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultCodeUploadReturnValueDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_800(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_800(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_get_storage_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorContractsApiGetStorageInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).address,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_15(
                &raw const (*ptr).key,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_contracts_api_get_storage_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultOptBytesContractAccessError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_802(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_802(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_delegate_info_get_delegates_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_delegate_info_get_delegates_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorDelegateInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_804(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_804(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_delegate_info_get_delegate_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorDelegateInfoGetDelegateInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).delegate_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_delegate_info_get_delegate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptDelegateInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_811(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_811(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_delegate_info_get_delegated_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorDelegateInfoGetDelegatedInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).delegatee_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_delegate_info_get_delegated_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleDelegateInfoTupleNetUidAlphaBalanceCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_812(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_812(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neurons_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoGetNeuronsInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neurons_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_816(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_816(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neuron_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoGetNeuronInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_43(
                &raw const (*ptr).uid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neuron_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptNeuronInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_820(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_820(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neurons_lite_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoGetNeuronsLiteInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neurons_lite_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoLiteCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_821(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_821(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neuron_lite_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoGetNeuronLiteInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_43(
                &raw const (*ptr).uid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_neuron_info_get_neuron_lite_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptNeuronInfoLite>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_823(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_823(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_info_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetInfoInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_824(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_824(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnets_info_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnets_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_828(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_828(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_info_v2_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetInfoV2Input>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_info_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetInfov2>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_829(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_829(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnets_info_v2_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnets_info_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetInfov2Cursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_831(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_831(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_hyperparams_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetHyperparamsInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_hyperparams_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetHyperparams>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_832(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_832(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_hyperparams_v2_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetHyperparamsV2Input>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_hyperparams_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetHyperparamsV2>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_834(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_834(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_dynamic_info_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_dynamic_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptDynamicInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_837(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_837(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_metagraphs_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_metagraphs_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMetagraphCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_843(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_843(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_metagraph_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetMetagraphInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_metagraph_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMetagraph>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_844(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_844(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_mechagraphs_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_mechagraphs_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMetagraphCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_843(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_843(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_mechagraph_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetMechagraphInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_80(
                &raw const (*ptr).mecid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_mechagraph_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMetagraph>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_844(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_844(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_dynamic_info_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetDynamicInfoInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_dynamic_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptDynamicInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_838(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_838(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_state_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetStateInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_state_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_855(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_855(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_selective_metagraph_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSelectiveMetagraphInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_186(
                &raw const (*ptr).metagraph_indexes,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_selective_metagraph_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSelectiveMetagraph>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_858(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_858(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_coldkey_auto_stake_hotkey_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetColdkeyAutoStakeHotkeyInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_coldkey_auto_stake_hotkey_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptAccountId32>>,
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
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_selective_mechagraph_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSelectiveMechagraphInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_80(
                &raw const (*ptr).subid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_186(
                &raw const (*ptr).metagraph_indexes,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_selective_mechagraph_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSelectiveMetagraph>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_858(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_858(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_to_prune_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_to_prune_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptNetUid>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_194(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_194(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_account_id_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetAccountIdInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_account_id_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptAccountId32>>,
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
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_next_epoch_start_block_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetNextEpochStartBlockInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_next_epoch_start_block_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptU64>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_202(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_202(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_block_emission_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_block_emission_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_hyperparams_v3_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetHyperparamsV3Input>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_hyperparams_v3_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptHyperparamEntryCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_882(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_882(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_emission_weights_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetEmissionWeightsInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_emission_weights_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetEmissionWeightsInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_886(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_886(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_emission_weights_v2_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetSubnetEmissionWeightsV2Input>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_subnet_emission_weights_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetEmissionWeightsInfoV2>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_888(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_888(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_credited_flow_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetCreditedFlowInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_credited_flow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleOptU64BoolI128U128I128>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_890(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_890(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_credited_flow_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_credited_flow_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidI128U128I128U16Cursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_891(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_891(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_emission_gate_info_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetInfoGetEmissionGateInfoInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_emission_gate_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptEmissionGateInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_893(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_893(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_emission_gate_info_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_all_emission_gate_info_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEmissionGateInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_895(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_895(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_flow_params_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_info_get_flow_params_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorFlowParams>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_896(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_896(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_info_for_coldkey_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetStakeInfoForColdkeyInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_info_for_coldkey_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_897(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_897(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_info_for_coldkeys_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetStakeInfoForColdkeysInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_183(
                &raw const (*ptr).coldkey_accounts,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_info_for_coldkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32StakeInfoCursorCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_899(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_899(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_info_for_hotkey_coldkey_netuid_encode(
    input: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorStakeInfoGetStakeInfoForHotkeyColdkeyNetuidInput,
        >,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_info_for_hotkey_coldkey_netuid_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptStakeInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_901(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_901(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_availability_for_coldkeys_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetStakeAvailabilityForColdkeysInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_183(
                &raw const (*ptr).coldkey_accounts,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_902(
                &raw const (*ptr).netuids,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_availability_for_coldkeys_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorTupleAccountId32TupleNetUidStakeAvailabilityCursorCursor,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_903(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_903(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_fee_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetStakeFeeInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_910(
                &raw const (*ptr).origin,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).origin_coldkey_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_910(
                &raw const (*ptr).destination,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).destination_coldkey_account,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_7(
                &raw const (*ptr).amount,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_stake_fee_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_coldkey_lock_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetColdkeyLockInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_coldkey_lock_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptLockState>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_911(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_911(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_hotkey_conviction_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetHotkeyConvictionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_hotkey_conviction_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_most_convicted_hotkey_on_subnet_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorStakeInfoGetMostConvictedHotkeyOnSubnetInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_stake_info_get_most_convicted_hotkey_on_subnet_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptAccountId32>>,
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
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_network_registration_cost_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_network_registration_cost_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_commit_burn_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetRegistrationGetCommitBurnInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_80(
                &raw const (*ptr).mecid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_2(
                &raw const (*ptr).channel,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_commit_burn_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptCommitBurnParameters>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_912(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_912(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_channel_commitment_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetRegistrationGetChannelCommitmentInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_80(
                &raw const (*ptr).mecid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_2(
                &raw const (*ptr).channel,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_channel_commitment_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_mech_weight_delegate_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorSubnetRegistrationGetMechWeightDelegateInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_80(
                &raw const (*ptr).mecid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_subnet_registration_get_mech_weight_delegate_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptAccountId32>>,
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
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_owed_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetRootBasketOwedInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_owed_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_payout_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBasketPayoutInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_payout_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_validator_basket_nav_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetValidatorBasketNavInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_validator_basket_nav_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_validator_basket_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetValidatorBasketInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_validator_basket_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidAlphaBalanceTaoBalanceCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_913(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_913(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_total_nav_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_total_nav_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_validator_basket_summary_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetValidatorBasketSummaryInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_validator_basket_summary_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketSummary>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_915(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_915(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_all_validator_baskets_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_all_validator_baskets_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketSummaryCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_918(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_918(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_positions_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetRootBasketPositionsInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_positions_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64TaoBalanceCursor>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_919(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_919(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_position_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBasketPositionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_position_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptBasketPosition>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_921(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_921(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_portfolio_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetRootBasketPortfolioInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_portfolio_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketPositionCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_923(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_923(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_pricing_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBetaPricingInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_pricing_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptBetaPricing>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_924(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_924(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_all_beta_pricing_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetAllBetaPricingInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_81(
                &raw const (*ptr).start_after,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_4(
                &raw const (*ptr).limit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_all_beta_pricing_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaPricingPage>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_926(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_926(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_index_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_index_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleSubstrateFixedU128SubstrateFixedU128>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_520(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_520(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_position_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBetaPositionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_position_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptBetaPosition>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_928(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_928(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_portfolio_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBetaPortfolioInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_beta_portfolio_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaPositionCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_930(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_930(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_trading_status_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBasketTradingStatusInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_trading_status_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketTradingStatus>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_931(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_931(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_claim_preview_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBasketClaimPreviewInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_claim_preview_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptBasketClaimPreview>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_932(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_932(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_claim_previews_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetRootBasketClaimPreviewsInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_root_basket_claim_previews_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketClaimPreviewCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_934(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_934(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_redeem_preview_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBetaBasketGetBasketRedeemPreviewInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_202(
                &raw const (*ptr).shares,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_beta_basket_get_basket_redeem_preview_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptBasketRedeemPreview>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_935(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_935(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_get_gamma_deposit_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaGetGammaDepositInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_0(
                &raw const (*ptr).hotkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_get_gamma_deposit_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptGammaDepositInfo>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_937(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_937(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_get_gamma_deposits_for_coldkey_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorGammaGetGammaDepositsForColdkeyInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_get_gamma_deposits_for_coldkey_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaDepositInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_939(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_939(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_sim_mint_gamma_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaSimMintGammaInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_6(
                &raw const (*ptr).amount,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_sim_mint_gamma_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorResultTupleAlphaBalanceTaoBalanceGammaBalanceDispatchError,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_940(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_940(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_sim_mint_gamma_with_stake_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaSimMintGammaWithStakeInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_44(
                &raw const (*ptr).alpha_amount,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_sim_mint_gamma_with_stake_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorResultTupleAlphaBalanceTaoBalanceGammaBalanceDispatchError,
        >,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_940(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_940(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_get_gamma_balances_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaGetGammaBalancesInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_gamma_get_gamma_balances_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidGammaBalanceCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_942(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_942(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_proxy_filter_get_proxy_types_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_proxy_filter_get_proxy_types_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyTypeInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_944(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_944(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_proxy_filter_get_proxy_filters_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyFilterGetProxyFiltersInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_516(
                &raw const (*ptr).proxy_types,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_proxy_filter_get_proxy_filters_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyFilterInfoCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_946(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_946(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_total_tao_burned_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_total_tao_burned_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_total_tao_recycled_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_total_tao_recycled_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_tao_burned_last_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_tao_burned_last_block_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_tao_recycled_last_block_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_tao_recycled_last_block_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_tao_removal_mode_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_tao_removal_get_tao_removal_mode_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_babe_api_configuration_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_configuration_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorBabeConfiguration>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_953(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_953(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_current_epoch_start_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_current_epoch_start_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_babe_api_current_epoch_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_current_epoch_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEpoch>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_958(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_958(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_next_epoch_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_next_epoch_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorEpoch>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_958(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_958(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_generate_key_ownership_proof_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorBabeApiGenerateKeyOwnershipProofInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_99(
                &raw const (*ptr).slot,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_956(
                &raw const (*ptr).authority_id,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_generate_key_ownership_proof_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptOpaqueKeyOwnershipProof>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_960(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_960(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_submit_report_equivocation_unsigned_extrinsic_encode(
    input: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorBabeApiSubmitReportEquivocationUnsignedExtrinsicInput,
        >,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_962(
                &raw const (*ptr).equivocation_proof,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_961(
                &raw const (*ptr).key_owner_proof,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_babe_api_submit_report_equivocation_unsigned_extrinsic_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptUnit>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_767(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_767(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_params_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_params_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorParamsView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_963(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_963(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_market_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingMarketInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_market_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMarketViewV1>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_964(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_964(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_market_v2_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingMarketV2Input>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_market_v2_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMarketView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_966(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_966(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_position_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingPositionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_position_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptPositionView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_968(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_968(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_positions_of_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingPositionsOfInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_positions_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorPositionViewCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_970(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_970(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_open_short_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingQuoteOpenShortInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_7(
                &raw const (*ptr).q,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_open_short_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorResultOpenQuoteDispatchError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_971(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_971(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_close_short_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingQuoteCloseShortInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_close_short_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorResultCloseQuoteDispatchError>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_973(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_973(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_long_params_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_long_params_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLongParamsView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_975(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_975(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_long_position_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingLongPositionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_long_position_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptLongPositionView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_976(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_976(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_longs_of_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingLongsOfInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_longs_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLongPositionViewCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_978(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_978(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_open_long_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingQuoteOpenLongInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_7(
                &raw const (*ptr).lifted_tao,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_7(
                &raw const (*ptr).collateral_alpha,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_open_long_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultLongOpenQuoteDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_979(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_979(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_close_long_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingQuoteCloseLongInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_close_long_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultLongCloseQuoteDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_981(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_981(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_buy_long_position_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingBuyLongPositionInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_buy_long_position_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptLongPositionView>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_976(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_976(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_buy_longs_of_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingBuyLongsOfInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_buy_longs_of_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorLongPositionViewCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_978(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_978(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_open_buy_long_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingQuoteOpenBuyLongInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_7(
                &raw const (*ptr).lifted_tao,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_7(
                &raw const (*ptr).collateral_alpha,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_open_buy_long_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultBuyLongOpenQuoteDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_983(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_983(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_close_buy_long_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorLendingQuoteCloseBuyLongInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_0(
                &raw const (*ptr).coldkey,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_lending_quote_close_buy_long_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorResultBuyLongCloseQuoteDispatchError>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_985(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_985(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_current_alpha_price_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapCurrentAlphaPriceInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_current_alpha_price_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_swap_current_alpha_price_all_encode(
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic_empty(out, out_written, |sink| {
            let _ = sink;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_current_alpha_price_all_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetPriceCursor>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_987(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_987(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_sim_swap_tao_for_alpha_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapSimSwapTaoForAlphaInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_6(
                &raw const (*ptr).tao,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_sim_swap_tao_for_alpha_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSimSwapResult>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_989(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_989(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_sim_swap_alpha_for_tao_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorSwapSimSwapAlphaForTaoInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_42(
                &raw const (*ptr).netuid,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_44(
                &raw const (*ptr).alpha,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_swap_sim_swap_alpha_for_tao_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorSimSwapResult>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_989(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_989(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_try_decode_shielded_tx_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorShieldApiTryDecodeShieldedTxInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_448(
                &raw const (*ptr).uxt,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_try_decode_shielded_tx_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<core::ptr::NonNull<crate::types::BtSubtensorOptShieldedTransaction>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_990(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_990(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_is_shielded_using_current_key_encode(
    input: Option<
        core::ptr::NonNull<crate::types::BtSubtensorShieldApiIsShieldedUsingCurrentKeyInput>,
    >,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_234(
                &raw const (*ptr).key_hash,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_is_shielded_using_current_key_decode(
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
pub unsafe extern "C" fn bt_subtensor_api_shield_api_try_unshield_tx_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorShieldApiTryUnshieldTxInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_15(
                &raw const (*ptr).dec_key_bytes,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            crate::encode::encode_type_991(
                &raw const (*ptr).shielded_tx,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_try_unshield_tx_decode(
    encoded: bittensor_c::slice::Slice,
    out_value: Option<
        core::ptr::NonNull<crate::types::BtSubtensorOptFpSelfContainedUncheckedExtrinsic>,
    >,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::decode_external(
            encoded,
            out_value,
            |b| crate::skip::skip_type_992(b, bittensor_metadata::depth::Depth::ROOT),
            |b, out| crate::decode::decode_type_992(b, bittensor_metadata::depth::Depth::ROOT, out),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_carrier_dispatched_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorShieldApiCarrierDispatchedInput>>,
    out: bittensor_c::slice::MutSlice,
    out_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {
            crate::encode::encode_type_448(
                &raw const (*ptr).uxt,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )?;
            Ok(())
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_api_shield_api_carrier_dispatched_decode(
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
