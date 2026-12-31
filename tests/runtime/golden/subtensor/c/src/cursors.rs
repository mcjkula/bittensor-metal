//! Deduplicated sequence cursor `next` exports.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_digest_item_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorDigestItem>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530001u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530001u32 => {
                let after = crate::skip::skip_type_18(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_18(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_pq_authority_id_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTuplePqAuthorityIdU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530002u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530002u32 => {
                let after = crate::skip::skip_type_35(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_35(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_u64_account_id32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64AccountId32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530003u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530003u32 => {
                let after = crate::skip::skip_type_51(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_51(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_h256_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<bittensor_c::crypto::ecdsa::H256>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530004u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530004u32 => {
                let after = crate::skip::skip_type_14(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_14(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_net_uid_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<bittensor_c::subtensor::weights::NetUid>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530005u32 | 0x43530013u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530005u32 => {
                let after = crate::skip::skip_type_54(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_54(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x43530013u32 => {
                let after = crate::skip::skip_type_42(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_42(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_alpha_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530006u32 | 0x4353004Bu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530006u32 => {
                let after = crate::skip::skip_type_44(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_44(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x4353004Bu32 => {
                let after =
                    crate::skip::skip_type_815(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_815(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<u64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530007u32 | 0x4353004Au32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530007u32 => {
                let after = crate::skip::skip_type_7(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_7(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x4353004Au32 => {
                let after = crate::skip::skip_type_13(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_13(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530008u32 | 0x4353003Au32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530008u32 => {
                let after = crate::skip::skip_type_79(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_79(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x4353003Au32 => {
                let after =
                    crate::skip::skip_type_810(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_810(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_event_record_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorEventRecord>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530009u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530009u32 => {
                let after = crate::skip::skip_type_21(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_21(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_u32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU32U32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353000Au32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353000Au32 => {
                let after = crate::skip::skip_type_89(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_89(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_bytes8_u32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytes8U32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353000Bu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353000Bu32 => {
                let after =
                    crate::skip::skip_type_159(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_159(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_authority_id_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorPqAuthorityId>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353000Cu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353000Cu32 => {
                let after = crate::skip::skip_type_36(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_36(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_balance_lock_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBalanceLock>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353000Du32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353000Du32 => {
                let after =
                    crate::skip::skip_type_478(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_478(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_reserve_data_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorReserveData>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353000Eu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353000Eu32 => {
                let after =
                    crate::skip::skip_type_482(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_482(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_id_amount_runtime_hold_reason_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorIdAmountRuntimeHoldReason>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353000Fu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353000Fu32 => {
                let after =
                    crate::skip::skip_type_485(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_485(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_id_amount_runtime_freeze_reason_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorIdAmountRuntimeFreezeReason>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530010u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530010u32 => {
                let after =
                    crate::skip::skip_type_492(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_492(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_deferred_basket_debt_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidDeferredBasketDebt>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530011u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530011u32 => {
                let after =
                    crate::skip::skip_type_506(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_506(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_account_id32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<bittensor_c::crypto::account_ids::AccountId32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530012u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530012u32 => {
                let after = crate::skip::skip_type_0(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_0(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_network_registration_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorNetworkRegistrationInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530014u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530014u32 => {
                let after =
                    crate::skip::skip_type_531(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_531(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_u16_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<u16>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530015u32 | 0x43530049u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530015u32 => {
                let after = crate::skip::skip_type_43(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_43(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x43530049u32 => {
                let after =
                    crate::skip::skip_type_190(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_190(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64U64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530016u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530016u32 => {
                let after =
                    crate::skip::skip_type_535(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_535(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_bool_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<u8>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530017u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530017u32 => {
                let after = crate::skip::skip_type_10(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_10(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_per_u16_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorPerU16>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530018u32 | 0x4353004Cu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530018u32 => {
                let after = crate::skip::skip_type_47(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_47(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x4353004Cu32 => {
                let after =
                    crate::skip::skip_type_806(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_806(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_u16_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU16U16>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530019u32 | 0x4353003Fu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530019u32 => {
                let after =
                    crate::skip::skip_type_526(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_526(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            0x4353003Fu32 => {
                let after =
                    crate::skip::skip_type_189(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_189(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_h256_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleH256U64U64U64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353001Au32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353001Au32 => {
                let after =
                    crate::skip::skip_type_550(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_550(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_u64_bytes_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64BytesU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353001Bu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353001Bu32 => {
                let after =
                    crate::skip::skip_type_553(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_553(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_bytes_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32BytesU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353001Cu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353001Cu32 => {
                let after =
                    crate::skip::skip_type_555(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_555(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_fixed_i128_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidFixedI128>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353001Du32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353001Du32 => {
                let after =
                    crate::skip::skip_type_563(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_563(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_u16_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU16U64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353001Eu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353001Eu32 => {
                let after =
                    crate::skip::skip_type_571(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_571(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_opt_scheduled_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorOptScheduled>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353001Fu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353001Fu32 => {
                let after =
                    crate::skip::skip_type_609(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_609(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_proxy_definition_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyDefinition>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530020u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530020u32 => {
                let after =
                    crate::skip::skip_type_618(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_618(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_announcement_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAnnouncement>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530021u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530021u32 => {
                let after =
                    crate::skip::skip_type_622(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_622(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_account_id32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidAccountId32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530022u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530022u32 => {
                let after =
                    crate::skip::skip_type_497(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_497(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_data_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorData>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530023u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530023u32 => {
                let after =
                    crate::skip::skip_type_219(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_219(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_bytes_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytesU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530024u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530024u32 => {
                let after =
                    crate::skip::skip_type_633(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_633(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_authority_registration_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorPqAuthorityRegistration>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530025u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530025u32 => {
                let after =
                    crate::skip::skip_type_639(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_639(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_pq_authority_id_account_id32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTuplePqAuthorityIdAccountId32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530026u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530026u32 => {
                let after =
                    crate::skip::skip_type_645(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_645(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_access_list_item_view_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAccessListItemView>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530027u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530027u32 => {
                let after =
                    crate::skip::skip_type_377(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_377(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_authorization_list_item_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAuthorizationListItem>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530028u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530028u32 => {
                let after =
                    crate::skip::skip_type_382(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_382(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_log_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorLog>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530029u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530029u32 => {
                let after =
                    crate::skip::skip_type_112(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_112(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_transaction_v3_view_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionV3View>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353002Au32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353002Au32 => {
                let after =
                    crate::skip::skip_type_370(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_370(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_ethereum_header_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorEthereumHeader>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353002Bu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353002Bu32 => {
                let after =
                    crate::skip::skip_type_660(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_660(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_receipt_v4_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorReceiptV4>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353002Cu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353002Cu32 => {
                let after =
                    crate::skip::skip_type_657(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_657(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_transaction_status_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTransactionStatus>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353002Du32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353002Du32 => {
                let after =
                    crate::skip::skip_type_652(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_652(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_h160_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<bittensor_c::evm::H160>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353002Eu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353002Eu32 => {
                let after = crate::skip::skip_type_55(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_55(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_h256_tao_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleH256TaoBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353002Fu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353002Fu32 => {
                let after =
                    crate::skip::skip_type_684(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_684(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_u64_order_approval_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleU64OrderApproval>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530030u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530030u32 => {
                let after =
                    crate::skip::skip_type_707(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_707(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_side_net_uid_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleSideNetUid>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530031u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530031u32 => {
                let after =
                    crate::skip::skip_type_727(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_727(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_u32_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<u32>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530032u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530032u32 => {
                let after = crate::skip::skip_type_4(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_4(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_fp_self_contained_unchecked_extrinsic_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<
        core::ptr::NonNull<crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsic>,
    >,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530033u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530033u32 => {
                let after =
                    crate::skip::skip_type_448(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_448(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_bytes8_bytes_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytes8Bytes>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530034u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530034u32 => {
                let after =
                    crate::skip::skip_type_749(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_749(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_str_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530035u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530035u32 => {
                let after =
                    crate::skip::skip_type_108(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_108(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_bytes_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<bittensor_c::slice::Slice>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530036u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530036u32 => {
                let after = crate::skip::skip_type_15(tail, bittensor_metadata::depth::Depth::ROOT)
                    .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_15(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_app_sr25519_public_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAppSr25519Public>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530037u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530037u32 => {
                let after =
                    crate::skip::skip_type_759(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_759(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_bytes_key_type_id_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleBytesKeyTypeId>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530038u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530038u32 => {
                let after =
                    crate::skip::skip_type_764(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_764(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_sp_consensus_grandpa_public_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleSpConsensusGrandpaPublicU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530039u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530039u32 => {
                let after =
                    crate::skip::skip_type_350(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_350(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_tuple_net_uid_u64_cursor_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32TupleNetUidU64Cursor>,
    >,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353003Bu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353003Bu32 => {
                let after =
                    crate::skip::skip_type_808(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_808(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_delegate_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorDelegateInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353003Cu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353003Cu32 => {
                let after =
                    crate::skip::skip_type_805(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_805(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_delegate_info_tuple_net_uid_alpha_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleDelegateInfoTupleNetUidAlphaBalance>,
    >,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353003Du32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353003Du32 => {
                let after =
                    crate::skip::skip_type_813(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_813(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_alpha_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32AlphaBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353003Eu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353003Eu32 => {
                let after =
                    crate::skip::skip_type_819(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_819(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_neuron_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530040u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530040u32 => {
                let after =
                    crate::skip::skip_type_817(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_817(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_neuron_info_lite_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorNeuronInfoLite>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530041u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530041u32 => {
                let after =
                    crate::skip::skip_type_822(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_822(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_u16_array2_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorU16Array2>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530042u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530042u32 => {
                let after =
                    crate::skip::skip_type_827(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_827(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        &raw mut (*item_ptr.as_ptr()).items,
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_opt_subnet_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530043u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530043u32 => {
                let after =
                    crate::skip::skip_type_824(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_824(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_opt_subnet_infov2_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorOptSubnetInfov2>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530044u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530044u32 => {
                let after =
                    crate::skip::skip_type_829(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_829(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_u8_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<u8>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530045u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530045u32 => {
                let after =
                    crate::skip::skip_type_841(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_841(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_opt_dynamic_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorOptDynamicInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530046u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530046u32 => {
                let after =
                    crate::skip::skip_type_838(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_838(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_opt_chain_identity_v2_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorOptChainIdentityV2>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530047u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530047u32 => {
                let after =
                    crate::skip::skip_type_847(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_847(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_axon_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAxonInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530048u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530048u32 => {
                let after =
                    crate::skip::skip_type_540(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_540(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tao_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTaoBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353004Du32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353004Du32 => {
                let after =
                    crate::skip::skip_type_182(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_182(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_tao_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32TaoBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353004Eu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353004Eu32 => {
                let after =
                    crate::skip::skip_type_854(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_854(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_opt_metagraph_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorOptMetagraph>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353004Fu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353004Fu32 => {
                let after =
                    crate::skip::skip_type_844(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_844(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_alpha_balance_cursor_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorAlphaBalanceCursor>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530050u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530050u32 => {
                let after =
                    crate::skip::skip_type_850(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_850(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_u8_cursor_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U8Cursor>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530051u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530051u32 => {
                let after =
                    crate::skip::skip_type_881(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_881(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_hyperparam_entry_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorHyperparamEntry>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530052u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530052u32 => {
                let after =
                    crate::skip::skip_type_884(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_884(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_i128_u128_i128_u16_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidI128U128I128U16>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530053u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530053u32 => {
                let after =
                    crate::skip::skip_type_892(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_892(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_emission_gate_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorEmissionGateInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530054u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530054u32 => {
                let after =
                    crate::skip::skip_type_894(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_894(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_stake_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorStakeInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530055u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530055u32 => {
                let after =
                    crate::skip::skip_type_898(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_898(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_stake_info_cursor_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32StakeInfoCursor>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530056u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530056u32 => {
                let after =
                    crate::skip::skip_type_900(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_900(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_stake_availability_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidStakeAvailability>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530057u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530057u32 => {
                let after =
                    crate::skip::skip_type_907(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_907(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_tuple_net_uid_stake_availability_cursor_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<
        core::ptr::NonNull<
            crate::types::BtSubtensorTupleAccountId32TupleNetUidStakeAvailabilityCursor,
        >,
    >,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530058u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530058u32 => {
                let after =
                    crate::skip::skip_type_909(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_909(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_alpha_balance_tao_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<
        core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidAlphaBalanceTaoBalance>,
    >,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530059u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530059u32 => {
                let after =
                    crate::skip::skip_type_914(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_914(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_basket_holding_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketHolding>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353005Au32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353005Au32 => {
                let after =
                    crate::skip::skip_type_917(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_917(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_basket_summary_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketSummary>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353005Bu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353005Bu32 => {
                let after =
                    crate::skip::skip_type_915(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_915(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_account_id32_u64_tao_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleAccountId32U64TaoBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353005Cu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353005Cu32 => {
                let after =
                    crate::skip::skip_type_920(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_920(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_basket_position_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketPosition>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353005Du32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353005Du32 => {
                let after =
                    crate::skip::skip_type_922(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_922(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_beta_pricing_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaPricing>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353005Eu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353005Eu32 => {
                let after =
                    crate::skip::skip_type_925(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_925(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_beta_position_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBetaPosition>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x4353005Fu32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x4353005Fu32 => {
                let after =
                    crate::skip::skip_type_929(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_929(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_basket_claim_preview_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorBasketClaimPreview>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530060u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530060u32 => {
                let after =
                    crate::skip::skip_type_933(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_933(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_gamma_deposit_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorGammaDepositInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530061u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530061u32 => {
                let after =
                    crate::skip::skip_type_938(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_938(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_net_uid_gamma_balance_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleNetUidGammaBalance>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530062u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530062u32 => {
                let after =
                    crate::skip::skip_type_943(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_943(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_proxy_type_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyTypeInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530063u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530063u32 => {
                let after =
                    crate::skip::skip_type_945(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_945(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_call_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorCallInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530064u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530064u32 => {
                let after =
                    crate::skip::skip_type_950(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_950(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_proxy_filter_info_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorProxyFilterInfo>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530065u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530065u32 => {
                let after =
                    crate::skip::skip_type_947(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_947(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_tuple_sp_consensus_babe_public_u64_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorTupleSpConsensusBabePublicU64>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530066u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530066u32 => {
                let after =
                    crate::skip::skip_type_955(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_955(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_position_view_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorPositionView>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530067u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530067u32 => {
                let after =
                    crate::skip::skip_type_969(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_969(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_long_position_view_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorLongPositionView>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530068u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530068u32 => {
                let after =
                    crate::skip::skip_type_977(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_977(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_subnet_price_cursor_next(
    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,
    out_item: Option<core::ptr::NonNull<crate::types::BtSubtensorSubnetPrice>>,
    out_has_item: Option<core::ptr::NonNull<u8>>,
) -> bittensor_c::status::Status {
    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {
        let carrier = bittensor_c::admission::admitted_struct(cursor)?;
        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;
        let flag = bittensor_c::admission::admitted(out_has_item)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        let slice = stored.admit_slice()?;
        let _ = bittensor_c::range::admit(
            [
                bittensor_c::range::Extent::pointee(Some(carrier)),
                bittensor_c::range::Extent::pointee(Some(item_ptr)),
                bittensor_c::range::Extent::pointee(Some(flag)),
            ],
            [slice.extent()],
        )
        .map_err(bittensor_c::status::Status::ranges)?;
        if !matches!(stored.state.tag, 0x43530069u32) {
            return Err(bittensor_c::status::Status::InvalidArgument);
        }
        if stored.state.remaining == 0 {
            unsafe { flag.write_unaligned(0) };
            return Ok(());
        }
        let bytes = unsafe { slice.bytes() }.map_err(bittensor_c::status::Status::extent)?;
        let tail = bytes
            .get(stored.state.offset..)
            .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
        match stored.state.tag {
            0x43530069u32 => {
                let after =
                    crate::skip::skip_type_988(tail, bittensor_metadata::depth::Depth::ROOT)
                        .map_err(crate::support::DecodeError::to_status)?;
                if stored.state.remaining == 1 && !after.is_empty() {
                    return Err(bittensor_c::status::Status::RuntimeDecodeMalformed);
                }
                let consumed = tail.len().saturating_sub(after.len());
                let next_offset = stored
                    .state
                    .offset
                    .checked_add(consumed)
                    .ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;
                unsafe { item_ptr.as_ptr().write_bytes(0, 1) };
                let _ = unsafe {
                    crate::decode::decode_type_988(
                        tail,
                        bittensor_metadata::depth::Depth::ROOT,
                        item_ptr.as_ptr(),
                    )
                }
                .map_err(crate::support::DecodeError::to_status)?;
                stored.state.offset = next_offset;
                stored.state.remaining = stored.state.remaining.saturating_sub(1);
                unsafe { carrier.write_unaligned(stored) };
                unsafe { flag.write_unaligned(1) };
                Ok(())
            }
            _ => Err(bittensor_c::status::Status::InvalidArgument),
        }
    })())
}
