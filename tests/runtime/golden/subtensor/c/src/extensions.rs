//! Transaction extension encoders and aggregate extrinsic extension helpers.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_non_zero_sender_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_spec_version_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = ptr;
                sink.write_bytes(&crate::SPEC_VERSION.to_le_bytes())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_tx_version_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = ptr;
                sink.write_bytes(&crate::TRANSACTION_VERSION.to_le_bytes())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_genesis_encode(
    input: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            input,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                crate::encode::encode_type_14(ptr, bittensor_metadata::depth::Depth::ROOT, sink)
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_mortality_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorCheckMortalityInput>>,
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            input,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let d = bittensor_metadata::depth::Depth::try_from_level(1)
                    .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
                crate::encode::encode_type_456(&raw const (*ptr).value, d, sink)
            },
            |ptr, sink| {
                crate::encode::encode_type_14(
                    &raw const (*ptr).implicit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_nonce_encode(
    input: Option<core::ptr::NonNull<u32>>,
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            input,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let d = bittensor_metadata::depth::Depth::try_from_level(1)
                    .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
                crate::encode::encode_type_143(ptr, d, sink)
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_weight_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_charge_transaction_payment_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            input,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let d = bittensor_metadata::depth::Depth::try_from_level(1)
                    .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
                crate::encode::encode_type_182(ptr, d, sink)
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_sudo_transaction_extension_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_shielded_tx_validity_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_subtensor_transaction_extension_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_drand_priority_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_pq_binding_encode(
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            None::<core::ptr::NonNull<()>>,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
            |ptr, sink| {
                let _ = (ptr, sink);
                Ok(())
            },
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extension_check_metadata_hash_encode(
    input: Option<core::ptr::NonNull<crate::types::BtSubtensorCheckMetadataHashInput>>,
    value_out: bittensor_c::slice::MutSlice,
    value_written: Option<core::ptr::NonNull<usize>>,
    implicit_out: bittensor_c::slice::MutSlice,
    implicit_written: Option<core::ptr::NonNull<usize>>,
) -> bittensor_c::status::Status {
    crate::support::status(unsafe {
        crate::support::publish_extension(
            input,
            value_out,
            value_written,
            implicit_out,
            implicit_written,
            |ptr, sink| {
                let d = bittensor_metadata::depth::Depth::try_from_level(1)
                    .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
                crate::encode::encode_type_468(&raw const (*ptr).mode, d, sink)
            },
            |ptr, sink| {
                crate::encode::encode_type_90(
                    &raw const (*ptr).implicit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )
            },
        )
    })
}

pub unsafe fn encode_all_explicit(
    ext: *const crate::types::BtSubtensorTransactionExtensions,
    sink: &mut crate::support::Sink<'_>,
) -> Result<(), crate::support::EncodeError> {
    let _ = (&ext, &sink);
    unsafe {
        let field = &raw const (*ext).check_mortality;
        let d = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
        crate::encode::encode_type_456(&raw const (*field).value, d, sink)
    }?;
    unsafe {
        let field = &raw const (*ext).check_nonce;
        let d = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
        crate::encode::encode_type_143(field, d, sink)
    }?;
    unsafe {
        let field = &raw const (*ext).charge_transaction_payment;
        let d = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
        crate::encode::encode_type_182(field, d, sink)
    }?;
    unsafe {
        let field = &raw const (*ext).check_metadata_hash;
        let d = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::support::EncodeError::NestingTooDeep)?;
        crate::encode::encode_type_468(&raw const (*field).mode, d, sink)
    }?;
    Ok(())
}

pub unsafe fn encode_all_implicit(
    ext: *const crate::types::BtSubtensorTransactionExtensions,
    sink: &mut crate::support::Sink<'_>,
) -> Result<(), crate::support::EncodeError> {
    let _ = (&ext, &sink);
    sink.write_bytes(&crate::SPEC_VERSION.to_le_bytes())?;
    sink.write_bytes(&crate::TRANSACTION_VERSION.to_le_bytes())?;
    unsafe {
        let field = &raw const (*ext).check_genesis;
        crate::encode::encode_type_14(field, bittensor_metadata::depth::Depth::ROOT, sink)
    }?;
    unsafe {
        let field = &raw const (*ext).check_mortality;
        crate::encode::encode_type_14(
            &raw const (*field).implicit,
            bittensor_metadata::depth::Depth::ROOT,
            sink,
        )
    }?;
    unsafe {
        let field = &raw const (*ext).check_metadata_hash;
        crate::encode::encode_type_90(
            &raw const (*field).implicit,
            bittensor_metadata::depth::Depth::ROOT,
            sink,
        )
    }?;
    Ok(())
}
