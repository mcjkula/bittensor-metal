//! Static-dispatch SCALE decoders for output-reachable scale-info types.

use crate::support::{self, DecodeError};
use bittensor_metadata::depth::Depth;

pub unsafe fn decode_type_0<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::crypto::account_ids::AccountId32,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = support::take_chunk::<32>(input)?;
    unsafe { (&raw mut (*out).bytes).write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_1<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 32],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<32>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_2<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u8,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let ([value], rest) = support::take_chunk::<1>(input)?;
    unsafe { out.write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_3<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).nonce) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).consumers) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).providers) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).sufficients) }?;
    rest = unsafe { decode_type_5(rest, child, &raw mut (*out).data) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_4<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u32,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<4>(input)?;
    unsafe { out.write_unaligned(u32::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_5<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountData,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).free) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).reserved) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).frozen) }?;
    rest = unsafe { decode_type_8(rest, child, &raw mut (*out).flags) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_6<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_7<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u64,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<8>(input)?;
    unsafe { out.write_unaligned(u64::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_8<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExtraFlags,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_9<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::scale::U128,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<16>(input)?;
    unsafe { (&raw mut (*out).bytes).write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_10<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u8,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (value, rest) = support::decode_bool(input)?;
    unsafe { out.write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_11<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerDispatchClassWeight,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).normal) }?;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).operational) }?;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).mandatory) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_12<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorWeight,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).ref_time) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).proof_size) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_13<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u64,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u64, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out)).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_14<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::crypto::ecdsa::H256,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = support::take_chunk::<32>(input)?;
    unsafe { (&raw mut (*out).bytes).write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_15<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let (bytes, rest) = support::decode_bytes(input, depth)?;
    unsafe { out.write_unaligned(support::slice_from_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_16<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDigestView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_17(rest, child, &raw mut (*out).logs) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_17<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDigestItemCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_18(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530001u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_18<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDigestItem,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_19(cur, child, &raw mut (*out).value.pre_runtime.field_0) }?;
            cur = unsafe { decode_type_15(cur, child, &raw mut (*out).value.pre_runtime.field_1) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_19(cur, child, &raw mut (*out).value.consensus.field_0) }?;
            cur = unsafe { decode_type_15(cur, child, &raw mut (*out).value.consensus.field_1) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_19(cur, child, &raw mut (*out).value.seal.field_0) }?;
            cur = unsafe { decode_type_15(cur, child, &raw mut (*out).value.seal.field_1) }?;
            Ok(cur)
        }
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_15(rest, child, &raw mut (*out).value.other) }
        }
        8 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_19<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 4],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<4>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_20<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEventRecordCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_21(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530009u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_21<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEventRecord,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_140(rest, child, &raw mut (*out).phase) }?;
    rest = unsafe { decode_type_22(rest, child, &raw mut (*out).event) }?;
    rest = unsafe { decode_type_52(rest, child, &raw mut (*out).topics) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_22<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRuntimeEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_23(rest, child, &raw mut (*out).value.system) }
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_33(rest, child, &raw mut (*out).value.grandpa) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_38(rest, child, &raw mut (*out).value.balances) }
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_40(rest, child, &raw mut (*out).value.transaction_payment) }
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_41(rest, child, &raw mut (*out).value.subtensor_module) }
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_83(rest, child, &raw mut (*out).value.utility) }
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_84(rest, child, &raw mut (*out).value.sudo) }
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_85(rest, child, &raw mut (*out).value.multisig) }
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_87(rest, child, &raw mut (*out).value.preimage) }
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_88(rest, child, &raw mut (*out).value.scheduler) }
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_91(rest, child, &raw mut (*out).value.proxy) }
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_94(rest, child, &raw mut (*out).value.commitments) }
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_96(rest, child, &raw mut (*out).value.admin_utils) }
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_100(rest, child, &raw mut (*out).value.safe_mode) }
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_102(rest, child, &raw mut (*out).value.ethereum) }
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_111(rest, child, &raw mut (*out).value.evm) }
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_113(rest, child, &raw mut (*out).value.base_fee) }
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_117(rest, child, &raw mut (*out).value.drand) }
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_118(rest, child, &raw mut (*out).value.crowdloan) }
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_120(rest, child, &raw mut (*out).value.swap) }
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_121(rest, child, &raw mut (*out).value.contracts) }
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_124(rest, child, &raw mut (*out).value.mev_shield) }
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_125(rest, child, &raw mut (*out).value.limit_orders) }
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_129(rest, child, &raw mut (*out).value.hashed_accounts) }
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_130(rest, child, &raw mut (*out).value.pq_keys) }
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_135(rest, child, &raw mut (*out).value.lending) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_23<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSystemEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_24(rest, child, &raw mut (*out).value.extrinsic_success) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_27(cur, child, &raw mut (*out).value.extrinsic_failed.dispatch_error)
            }?;
            cur = unsafe {
                decode_type_24(cur, child, &raw mut (*out).value.extrinsic_failed.dispatch_info)
            }?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.new_account) }
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.killed_account) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.remarked.sender) }?;
            cur = unsafe { decode_type_14(cur, child, &raw mut (*out).value.remarked.hash) }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.upgrade_authorized.code_hash)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.upgrade_authorized.check_version)
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(
                    cur,
                    child,
                    &raw mut (*out).value.rejected_invalid_authorized_upgrade.code_hash,
                )
            }?;
            cur = unsafe {
                decode_type_27(
                    cur,
                    child,
                    &raw mut (*out).value.rejected_invalid_authorized_upgrade.error,
                )
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_24<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDispatchEventInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).weight) }?;
    rest = unsafe { decode_type_25(rest, child, &raw mut (*out).class_) }?;
    rest = unsafe { decode_type_26(rest, child, &raw mut (*out).pays_fee) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_25<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDispatchClass,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_26<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPays,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_27<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_28(rest, child, &raw mut (*out).value.module) }
        }
        4 => {
            let _ = depth;
            Ok(rest)
        }
        5 => {
            let _ = depth;
            Ok(rest)
        }
        6 => {
            let _ = depth;
            Ok(rest)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_29(rest, child, &raw mut (*out).value.token) }
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_30(rest, child, &raw mut (*out).value.arithmetic) }
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_31(rest, child, &raw mut (*out).value.transactional) }
        }
        10 => {
            let _ = depth;
            Ok(rest)
        }
        11 => {
            let _ = depth;
            Ok(rest)
        }
        12 => {
            let _ = depth;
            Ok(rest)
        }
        13 => {
            let _ = depth;
            Ok(rest)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_32(rest, child, &raw mut (*out).value.trie) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_28<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorModuleError,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).index) }?;
    rest = unsafe { decode_type_19(rest, child, &raw mut (*out).error) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_29<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTokenError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_30<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorArithmeticError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_31<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionalError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_32<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTrieError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_33<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGrandpaEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_34(rest, child, &raw mut (*out).value.new_authorities) }
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_34<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTuplePqAuthorityIdU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_35(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530002u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_35<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTuplePqAuthorityIdU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_36(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_36<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqAuthorityId,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value.legacy) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_37(cur, child, &raw mut (*out).value.pq.scheme) }?;
            cur = unsafe { decode_type_15(cur, child, &raw mut (*out).value.pq.public_) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_37<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorConsensusSchemeId,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        1 | 2 | 3 | 4 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_38<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalancesEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.endowed.account) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.endowed.free_balance) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.dust_lost.account) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.dust_lost.amount) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.transfer.from) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.transfer.to) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.transfer.amount) }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.balance_set.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.balance_set.free) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.reserved.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.reserved.amount) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.unreserved.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.unreserved.amount) }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.reserve_repatriated.from)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.reserve_repatriated.to) }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.reserve_repatriated.amount)
            }?;
            cur = unsafe {
                decode_type_39(
                    cur,
                    child,
                    &raw mut (*out).value.reserve_repatriated.destination_status,
                )
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.deposit.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.deposit.amount) }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.withdraw.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.withdraw.amount) }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.slashed.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.slashed.amount) }?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.minted.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.minted.amount) }?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.burned.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.burned.amount) }?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.suspended.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.suspended.amount) }?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.restored.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.restored.amount) }?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.upgraded) }
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_6(rest, child, &raw mut (*out).value.issued) }
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_6(rest, child, &raw mut (*out).value.rescinded) }
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.locked.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.locked.amount) }?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.unlocked.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.unlocked.amount) }?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.frozen.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.frozen.amount) }?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.thawed.who) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.thawed.amount) }?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.total_issuance_forced.old)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.total_issuance_forced.new_)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_39<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalanceStatus,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_40<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionPaymentEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.transaction_fee_paid.who)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.transaction_fee_paid.actual_fee)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.transaction_fee_paid.tip)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_41<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.network_added.field_0) }?;
            cur =
                unsafe { decode_type_43(cur, child, &raw mut (*out).value.network_added.field_1) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_42(rest, child, &raw mut (*out).value.network_removed) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_added.field_0) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_added.field_1) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.stake_added.field_2) }?;
            cur = unsafe { decode_type_44(cur, child, &raw mut (*out).value.stake_added.field_3) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_added.field_4) }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.stake_added.field_5) }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_removed.field_0) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_removed.field_1) }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.stake_removed.field_2) }?;
            cur =
                unsafe { decode_type_44(cur, child, &raw mut (*out).value.stake_removed.field_3) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_removed.field_4) }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.stake_removed.field_5) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_moved.field_0) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_moved.field_1) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_moved.field_2) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_moved.field_3) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_moved.field_4) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.stake_moved.field_5) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_45(cur, child, &raw mut (*out).value.weights_set.field_0) }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.weights_set.field_1) }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.root_weights_set) }
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.neuron_registered.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.neuron_registered.field_1)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.neuron_registered.field_2)
            }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.bulk_neurons_registered.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.bulk_neurons_registered.field_1)
            }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.bulk_balances_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.bulk_balances_set.field_1)
            }?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.max_allowed_uids_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.max_allowed_uids_set.field_1)
            }?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.max_weight_limit_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.max_weight_limit_set.field_1)
            }?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.difficulty_set.field_0)
            }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.difficulty_set.field_1) }?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.adjustment_interval_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.adjustment_interval_set.field_1)
            }?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.registration_per_interval_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_43(
                    cur,
                    child,
                    &raw mut (*out).value.registration_per_interval_set.field_1,
                )
            }?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.max_registrations_per_block_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_43(
                    cur,
                    child,
                    &raw mut (*out).value.max_registrations_per_block_set.field_1,
                )
            }?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.activity_cutoff_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.activity_cutoff_set.field_1)
            }?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.rho_set.field_0) }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.rho_set.field_1) }?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.alpha_sigmoid_steepness_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_46(
                    cur,
                    child,
                    &raw mut (*out).value.alpha_sigmoid_steepness_set.field_1,
                )
            }?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.kappa_set.field_0) }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.kappa_set.field_1) }?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.min_allowed_weight_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.min_allowed_weight_set.field_1)
            }?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.validator_prune_len_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.validator_prune_len_set.field_1)
            }?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.scaling_law_power_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.scaling_law_power_set.field_1)
            }?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.weights_set_rate_limit_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.weights_set_rate_limit_set.field_1)
            }?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.immunity_period_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.immunity_period_set.field_1)
            }?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.bonds_moving_average_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.bonds_moving_average_set.field_1)
            }?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.bonds_penalty_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.bonds_penalty_set.field_1)
            }?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.bonds_reset_on_set.field_0)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.bonds_reset_on_set.field_1)
            }?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.max_allowed_validators_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.max_allowed_validators_set.field_1)
            }?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.axon_served.field_0) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.axon_served.field_1) }?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.prometheus_served.field_0)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.prometheus_served.field_1)
            }?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.delegate_added.field_0) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.delegate_added.field_1) }?;
            cur = unsafe {
                decode_type_47(cur, child, &raw mut (*out).value.delegate_added.field_2)
            }?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_47(rest, child, &raw mut (*out).value.default_take_set) }
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.weights_version_key_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.weights_version_key_set.field_1)
            }?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.min_difficulty_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.min_difficulty_set.field_1)
            }?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.max_difficulty_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.max_difficulty_set.field_1)
            }?;
            Ok(cur)
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.serving_rate_limit_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.serving_rate_limit_set.field_1)
            }?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.burn_set.field_0) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.burn_set.field_1) }?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.max_burn_set.field_0) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.max_burn_set.field_1) }?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.min_burn_set.field_0) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.min_burn_set.field_1) }?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_2(rest, child, &raw mut (*out).value.max_epochs_per_block_set) }
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.tx_rate_limit_set) }
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_7(rest, child, &raw mut (*out).value.tx_delegate_take_rate_limit_set)
            }
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_7(rest, child, &raw mut (*out).value.tx_child_key_take_rate_limit_set)
            }
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.admin_freeze_window_set) }
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_43(rest, child, &raw mut (*out).value.owner_hyperparam_rate_limit_set)
            }
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_47(rest, child, &raw mut (*out).value.min_child_key_take_set) }
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.min_child_key_take_per_subnet_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_47(
                    cur,
                    child,
                    &raw mut (*out).value.min_child_key_take_per_subnet_set.field_1,
                )
            }?;
            Ok(cur)
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_47(rest, child, &raw mut (*out).value.max_child_key_take_set) }
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.child_key_take_set.field_0)
            }?;
            cur = unsafe {
                decode_type_47(cur, child, &raw mut (*out).value.child_key_take_set.field_1)
            }?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_48(rest, child, &raw mut (*out).value.sudid) }
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.registration_allowed.field_0)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.registration_allowed.field_1)
            }?;
            Ok(cur)
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.pow_registration_allowed.field_0)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.pow_registration_allowed.field_1)
            }?;
            Ok(cur)
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.tempo_set.field_0) }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.tempo_set.field_1) }?;
            Ok(cur)
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.rao_recycled_for_registration_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.rao_recycled_for_registration_set.field_1,
                )
            }?;
            Ok(cur)
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.stake_threshold_set) }
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.adjustment_alpha_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.adjustment_alpha_set.field_1)
            }?;
            Ok(cur)
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.faucet.field_0) }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.faucet.field_1) }?;
            Ok(cur)
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.subnet_owner_cut_set) }
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.network_rate_limit_set) }
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.network_immunity_period_set) }
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.start_call_delay_set) }
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_6(rest, child, &raw mut (*out).value.network_min_lock_cost_set) }
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.subnet_limit_set) }
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_7(
                    rest,
                    child,
                    &raw mut (*out).value.network_lock_cost_reduction_interval_set,
                )
            }
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.take_decreased.field_0) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.take_decreased.field_1) }?;
            cur = unsafe {
                decode_type_47(cur, child, &raw mut (*out).value.take_decreased.field_2)
            }?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.take_increased.field_0) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.take_increased.field_1) }?;
            cur = unsafe {
                decode_type_47(cur, child, &raw mut (*out).value.take_increased.field_2)
            }?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.hotkey_swapped.coldkey) }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_swapped.old_hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_swapped.new_hotkey)
            }?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_47(rest, child, &raw mut (*out).value.max_delegate_take_set) }
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_47(rest, child, &raw mut (*out).value.min_delegate_take_set) }
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.coldkey_swap_announced.who)
            }?;
            cur = unsafe {
                decode_type_14(
                    cur,
                    child,
                    &raw mut (*out).value.coldkey_swap_announced.new_coldkey_hash,
                )
            }?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.coldkey_swap_reset) }
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.coldkey_swapped.old_coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.coldkey_swapped.new_coldkey)
            }?;
            Ok(cur)
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.coldkey_swap_disputed) }
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out)
                        .value
                        .all_balance_unstaked_and_transferred_to_new_coldkey
                        .current_coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out)
                        .value
                        .all_balance_unstaked_and_transferred_to_new_coldkey
                        .new_coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out)
                        .value
                        .all_balance_unstaked_and_transferred_to_new_coldkey
                        .total_balance,
                )
            }?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.arbitration_period_extended) }
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.set_children_scheduled.field_0)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.set_children_scheduled.field_1)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.set_children_scheduled.field_2)
            }?;
            cur = unsafe {
                decode_type_50(cur, child, &raw mut (*out).value.set_children_scheduled.field_3)
            }?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.set_children.field_0) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.set_children.field_1) }?;
            cur =
                unsafe { decode_type_50(cur, child, &raw mut (*out).value.set_children.field_2) }?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.chain_identity_set) }
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_42(rest, child, &raw mut (*out).value.subnet_identity_set) }
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_42(rest, child, &raw mut (*out).value.subnet_identity_removed) }
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.dissolve_network_scheduled.account)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.dissolve_network_scheduled.netuid)
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.dissolve_network_scheduled.execution_block,
                )
            }?;
            Ok(cur)
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_4(
                    rest,
                    child,
                    &raw mut (*out).value.coldkey_swap_announcement_delay_set,
                )
            }
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_4(
                    rest,
                    child,
                    &raw mut (*out).value.coldkey_swap_reannouncement_delay_set,
                )
            }
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_4(
                    rest,
                    child,
                    &raw mut (*out).value.dissolve_network_schedule_duration_set,
                )
            }
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.crv3_weights_committed.field_0)
            }?;
            cur = unsafe {
                decode_type_45(cur, child, &raw mut (*out).value.crv3_weights_committed.field_1)
            }?;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.crv3_weights_committed.field_2)
            }?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.weights_committed.field_0)
            }?;
            cur = unsafe {
                decode_type_45(cur, child, &raw mut (*out).value.weights_committed.field_1)
            }?;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.weights_committed.field_2)
            }?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.weights_revealed.field_0)
            }?;
            cur = unsafe {
                decode_type_45(cur, child, &raw mut (*out).value.weights_revealed.field_1)
            }?;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.weights_revealed.field_2)
            }?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.weights_batch_revealed.field_0)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.weights_batch_revealed.field_1)
            }?;
            cur = unsafe {
                decode_type_52(cur, child, &raw mut (*out).value.weights_batch_revealed.field_2)
            }?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_53(cur, child, &raw mut (*out).value.batch_weights_completed.field_0)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.batch_weights_completed.field_1)
            }?;
            Ok(cur)
        }
        90 => {
            let _ = depth;
            Ok(rest)
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.batch_weight_item_failed.field_0)
            }?;
            cur = unsafe {
                decode_type_27(cur, child, &raw mut (*out).value.batch_weight_item_failed.field_1)
            }?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.stake_transferred.field_0)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.stake_transferred.field_1)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.stake_transferred.field_2)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.stake_transferred.field_3)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.stake_transferred.field_4)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.stake_transferred.field_5)
            }?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_swapped.field_0) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_swapped.field_1) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_swapped.field_2) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_swapped.field_3) }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.stake_swapped.field_4) }?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.transfer_toggle.field_0)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.transfer_toggle.field_1)
            }?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_owner_hotkey_set.field_0)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.subnet_owner_hotkey_set.field_1)
            }?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.first_emission_block_number_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.first_emission_block_number_set.field_1,
                )
            }?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.alpha_recycled.field_0) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.alpha_recycled.field_1) }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.alpha_recycled.field_2)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.alpha_recycled.field_3)
            }?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.alpha_burned.field_0) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.alpha_burned.field_1) }?;
            cur =
                unsafe { decode_type_44(cur, child, &raw mut (*out).value.alpha_burned.field_2) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.alpha_burned.field_3) }?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.evm_key_associated.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.evm_key_associated.hotkey)
            }?;
            cur = unsafe {
                decode_type_55(cur, child, &raw mut (*out).value.evm_key_associated.evm_key)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.evm_key_associated.block_associated)
            }?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.crv3_weights_revealed.field_0)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.crv3_weights_revealed.field_1)
            }?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.commit_reveal_periods_set.field_0)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.commit_reveal_periods_set.field_1)
            }?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.commit_reveal_enabled.field_0)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.commit_reveal_enabled.field_1)
            }?;
            Ok(cur)
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_swapped_on_subnet.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_swapped_on_subnet.old_hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_swapped_on_subnet.new_hotkey)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.hotkey_swapped_on_subnet.netuid)
            }?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.subnet_lease_created.beneficiary)
            }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.subnet_lease_created.lease_id)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_lease_created.netuid)
            }?;
            cur = unsafe {
                decode_type_57(cur, child, &raw mut (*out).value.subnet_lease_created.end_block)
            }?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.subnet_lease_terminated.beneficiary)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_lease_terminated.netuid)
            }?;
            Ok(cur)
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.symbol_updated.netuid) }?;
            cur =
                unsafe { decode_type_15(cur, child, &raw mut (*out).value.symbol_updated.symbol) }?;
            Ok(cur)
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.commit_reveal_version_set) }
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.timelocked_weights_committed.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_45(
                    cur,
                    child,
                    &raw mut (*out).value.timelocked_weights_committed.field_1,
                )
            }?;
            cur = unsafe {
                decode_type_14(
                    cur,
                    child,
                    &raw mut (*out).value.timelocked_weights_committed.field_2,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.timelocked_weights_committed.field_3,
                )
            }?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_45(
                    cur,
                    child,
                    &raw mut (*out).value.timelocked_weights_revealed.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.timelocked_weights_revealed.field_1)
            }?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.auto_stake_added.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.auto_stake_added.destination)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.auto_stake_added.hotkey)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.auto_stake_added.owner) }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.auto_stake_added.incentive)
            }?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_45(
                    cur,
                    child,
                    &raw mut (*out).value.incentive_alpha_emitted_to_miners.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_58(
                    cur,
                    child,
                    &raw mut (*out).value.incentive_alpha_emitted_to_miners.emissions,
                )
            }?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.min_allowed_uids_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.min_allowed_uids_set.field_1)
            }?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.auto_stake_destination_set.coldkey)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.auto_stake_destination_set.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.auto_stake_destination_set.hotkey)
            }?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.min_non_immune_uids_set.field_0)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.min_non_immune_uids_set.field_1)
            }?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.root_claimed.coldkey) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.root_claimed.tao) }?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_deposited.hotkey)
            }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.basket_deposited.tao) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.basket_deposited.shares)
            }?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_staked_in.hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_staked_in.coldkey)
            }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.basket_staked_in.tao) }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.basket_staked_in.value) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.basket_staked_in.shares)
            }?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.basket_claimed.hotkey) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.basket_claimed.coldkey) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.basket_claimed.tao) }?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_holding_converted.hotkey)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.basket_holding_converted.netuid)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.basket_holding_converted.tao)
            }?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_42(rest, child, &raw mut (*out).value.voting_power_tracking_enabled)
            }
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.voting_power_tracking_disable_scheduled.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.voting_power_tracking_disable_scheduled.disable_at_block,
                )
            }?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_42(rest, child, &raw mut (*out).value.voting_power_tracking_disabled)
            }
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.voting_power_ema_alpha_set.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.voting_power_ema_alpha_set.alpha)
            }?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_lease_dividends_distributed.lease_id,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_lease_dividends_distributed.contributor,
                )
            }?;
            cur = unsafe {
                decode_type_44(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_lease_dividends_distributed.alpha,
                )
            }?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.add_stake_burn.netuid) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.add_stake_burn.hotkey) }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.add_stake_burn.amount) }?;
            cur =
                unsafe { decode_type_44(cur, child, &raw mut (*out).value.add_stake_burn.alpha) }?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_42(
                    rest,
                    child,
                    &raw mut (*out).value.network_dissolve_cleanup_completed,
                )
            }
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.coldkey_swap_cleared) }
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.transaction_fee_paid_with_alpha.who)
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.transaction_fee_paid_with_alpha.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_44(
                    cur,
                    child,
                    &raw mut (*out).value.transaction_fee_paid_with_alpha.alpha_fee,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.transaction_fee_paid_with_alpha.tao_amount,
                )
            }?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.burn_half_life_set.netuid)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.burn_half_life_set.burn_half_life)
            }?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.burn_increase_mult_set.netuid)
            }?;
            cur = unsafe {
                decode_type_59(
                    cur,
                    child,
                    &raw mut (*out).value.burn_increase_mult_set.burn_increase_mult,
                )
            }?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.auto_parent_delegation_enabled_set.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_10(
                    cur,
                    child,
                    &raw mut (*out).value.auto_parent_delegation_enabled_set.enabled,
                )
            }?;
            Ok(cur)
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_locked.coldkey) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_locked.hotkey) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_locked.netuid) }?;
            cur = unsafe { decode_type_44(cur, child, &raw mut (*out).value.stake_locked.amount) }?;
            Ok(cur)
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_unlocked.coldkey) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.stake_unlocked.hotkey) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.stake_unlocked.netuid) }?;
            cur =
                unsafe { decode_type_44(cur, child, &raw mut (*out).value.stake_unlocked.amount) }?;
            Ok(cur)
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.lock_moved.coldkey) }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.lock_moved.origin_hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.lock_moved.destination_hotkey)
            }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.lock_moved.netuid) }?;
            Ok(cur)
        }
        135 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.activity_cutoff_factor_milli_set.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.activity_cutoff_factor_milli_set.factor_milli,
                )
            }?;
            Ok(cur)
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.epoch_triggered.netuid)
            }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.epoch_triggered.by) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.epoch_triggered.fires_at)
            }?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.epoch_deferred.netuid) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.epoch_deferred.from_block)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.epoch_deferred.to_block)
            }?;
            Ok(cur)
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.epoch_skipped.netuid) }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.epoch_skipped.block) }?;
            Ok(cur)
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_owner_changed.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.subnet_owner_changed.old_coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.subnet_owner_changed.new_coldkey)
            }?;
            Ok(cur)
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.perpetual_lock_updated.coldkey)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.perpetual_lock_updated.netuid)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.perpetual_lock_updated.enabled)
            }?;
            Ok(cur)
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.network_registration_queued.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.network_registration_queued.hotkey)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.network_registration_queued.mechid)
            }?;
            cur = unsafe {
                decode_type_70(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_queued.identity,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_queued.lock_amount,
                )
            }?;
            cur = unsafe {
                decode_type_59(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_queued.median_subnet_alpha_price,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_queued.registration_block,
                )
            }?;
            Ok(cur)
        }
        142 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.reject_locked_alpha_updated.coldkey)
            }?;
            cur = unsafe {
                decode_type_10(
                    cur,
                    child,
                    &raw mut (*out).value.reject_locked_alpha_updated.enabled,
                )
            }?;
            Ok(cur)
        }
        143 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.stake_and_hotkey_transferred.origin_coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.stake_and_hotkey_transferred.destination_coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.stake_and_hotkey_transferred.origin_hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.stake_and_hotkey_transferred.destination_hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.stake_and_hotkey_transferred.origin_netuid,
                )
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.stake_and_hotkey_transferred.destination_netuid,
                )
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.stake_and_hotkey_transferred.amount)
            }?;
            Ok(cur)
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.collateral_locked.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.collateral_locked.hotkey)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.collateral_locked.locked)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.collateral_locked.total_locked)
            }?;
            Ok(cur)
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.min_collateral_set.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.min_collateral_set.hotkey)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.min_collateral_set.min_locked)
            }?;
            Ok(cur)
        }
        146 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.liquid_alpha_consensus_mode_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_72(
                    cur,
                    child,
                    &raw mut (*out).value.liquid_alpha_consensus_mode_set.field_1,
                )
            }?;
            Ok(cur)
        }
        147 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.beta_baseline_stamped) }
        }
        148 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_alpha_written_off.hotkey)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.basket_alpha_written_off.netuid)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.basket_alpha_written_off.alpha)
            }?;
            Ok(cur)
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_lease_dividend_skipped.lease_id,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_lease_dividend_skipped.contributor,
                )
            }?;
            cur = unsafe {
                decode_type_44(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_lease_dividend_skipped.alpha,
                )
            }?;
            Ok(cur)
        }
        150 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.share_pool_denominator_reconciled.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.share_pool_denominator_reconciled.netuid,
                )
            }?;
            Ok(cur)
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.basket_swapped.hotkey) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.basket_swapped.origin_netuid)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.basket_swapped.destination_netuid)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.basket_swapped.alpha_sold)
            }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.basket_swapped.tao_mid) }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.basket_swapped.alpha_bought)
            }?;
            Ok(cur)
        }
        152 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_claim_dust_skipped.hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_claim_dust_skipped.coldkey)
            }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.basket_claim_dust_skipped.rows)
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.basket_claim_dust_skipped.forfeited_tao_est,
                )
            }?;
            Ok(cur)
        }
        153 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_cancelled.coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_cancelled.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_cancelled.lock_id,
                )
            }?;
            cur = unsafe {
                decode_type_27(
                    cur,
                    child,
                    &raw mut (*out).value.network_registration_cancelled.error,
                )
            }?;
            Ok(cur)
        }
        154 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.epoch_consensus_set.field_0)
            }?;
            cur = unsafe {
                decode_type_73(cur, child, &raw mut (*out).value.epoch_consensus_set.field_1)
            }?;
            Ok(cur)
        }
        155 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.null_uids_pruning_progress.netuid)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.null_uids_pruning_progress.target)
            }?;
            cur = unsafe {
                decode_type_43(
                    cur,
                    child,
                    &raw mut (*out).value.null_uids_pruning_progress.remaining,
                )
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.null_uids_pruning_progress.removed)
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.null_uids_pruning_progress.cleared_commits,
                )
            }?;
            Ok(cur)
        }
        156 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.reject_staking_hotkey_growth_updated.coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_10(
                    cur,
                    child,
                    &raw mut (*out).value.reject_staking_hotkey_growth_updated.enabled,
                )
            }?;
            Ok(cur)
        }
        157 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_swap_stake_retained.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.hotkey_swap_stake_retained.old_hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.hotkey_swap_stake_retained.new_hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.hotkey_swap_stake_retained.netuid)
            }?;
            Ok(cur)
        }
        158 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_emission_weights_set.netuid)
            }?;
            cur = unsafe {
                decode_type_74(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_emission_weights_set.weights,
                )
            }?;
            Ok(cur)
        }
        159 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.tao_usd_price_fed) }
        }
        160 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.gamma_minted.netuid) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_minted.coldkey) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_minted.hotkey) }?;
            cur = unsafe {
                decode_type_75(cur, child, &raw mut (*out).value.gamma_minted.daily_spend_cap)
            }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.gamma_minted.tao) }?;
            cur = unsafe { decode_type_44(cur, child, &raw mut (*out).value.gamma_minted.alpha) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.gamma_minted.value) }?;
            cur = unsafe { decode_type_76(cur, child, &raw mut (*out).value.gamma_minted.gamma) }?;
            Ok(cur)
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.gamma_moved.netuid) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_moved.coldkey) }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_moved.origin_hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_moved.destination_hotkey)
            }?;
            cur = unsafe { decode_type_76(cur, child, &raw mut (*out).value.gamma_moved.amount) }?;
            Ok(cur)
        }
        162 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_deposit_closed.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_deposit_closed.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_deposit_closed.hotkey)
            }?;
            Ok(cur)
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_deposit_spender_set.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_deposit_spender_set.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_deposit_spender_set.hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_deposit_spender_set.spender)
            }?;
            Ok(cur)
        }
        164 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.gamma_deposit_daily_spend_cap_set.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.gamma_deposit_daily_spend_cap_set.coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.gamma_deposit_daily_spend_cap_set.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_75(
                    cur,
                    child,
                    &raw mut (*out).value.gamma_deposit_daily_spend_cap_set.daily_spend_cap,
                )
            }?;
            Ok(cur)
        }
        165 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.gamma_spent.netuid) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_spent.hotkey) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_spent.service) }?;
            cur = unsafe { decode_type_76(cur, child, &raw mut (*out).value.gamma_spent.amount) }?;
            Ok(cur)
        }
        166 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_spend_skipped.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_spend_skipped.hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_spend_skipped.spender)
            }?;
            cur = unsafe {
                decode_type_76(cur, child, &raw mut (*out).value.gamma_spend_skipped.amount)
            }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.gamma_spend_skipped.reference)
            }?;
            cur = unsafe {
                decode_type_27(cur, child, &raw mut (*out).value.gamma_spend_skipped.reason)
            }?;
            Ok(cur)
        }
        167 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.service_set.netuid) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.service_set.hotkey) }?;
            cur = unsafe { decode_type_77(cur, child, &raw mut (*out).value.service_set.url) }?;
            Ok(cur)
        }
        168 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.service_removed.netuid)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.service_removed.hotkey) }?;
            Ok(cur)
        }
        169 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_gamma_emission_set.netuid)
            }?;
            cur = unsafe {
                decode_type_78(cur, child, &raw mut (*out).value.subnet_gamma_emission_set.shares)
            }?;
            Ok(cur)
        }
        170 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_emission_minted.netuid)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_emission_minted.target)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_emission_minted.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_emission_minted.hotkey)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.gamma_emission_minted.alpha_sold)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.gamma_emission_minted.tao)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.gamma_emission_minted.alpha)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.gamma_emission_minted.value)
            }?;
            cur = unsafe {
                decode_type_76(cur, child, &raw mut (*out).value.gamma_emission_minted.gamma)
            }?;
            Ok(cur)
        }
        171 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.max_timelocked_commits_per_hotkey_set.field_0,
                )
            }?;
            cur = unsafe {
                decode_type_2(
                    cur,
                    child,
                    &raw mut (*out).value.max_timelocked_commits_per_hotkey_set.field_1,
                )
            }?;
            Ok(cur)
        }
        172 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.mech_weight_delegate_set.netuid)
            }?;
            cur = unsafe {
                decode_type_80(cur, child, &raw mut (*out).value.mech_weight_delegate_set.mecid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.mech_weight_delegate_set.hotkey)
            }?;
            cur = unsafe {
                decode_type_81(cur, child, &raw mut (*out).value.mech_weight_delegate_set.delegate)
            }?;
            Ok(cur)
        }
        173 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_deposited.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_deposited.coldkey)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_deposited.hotkey) }?;
            cur = unsafe {
                decode_type_75(cur, child, &raw mut (*out).value.gamma_deposited.daily_spend_cap)
            }?;
            cur = unsafe {
                decode_type_76(cur, child, &raw mut (*out).value.gamma_deposited.amount)
            }?;
            Ok(cur)
        }
        174 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_withdrawn.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_withdrawn.coldkey)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.gamma_withdrawn.hotkey) }?;
            cur = unsafe {
                decode_type_76(cur, child, &raw mut (*out).value.gamma_withdrawn.amount)
            }?;
            Ok(cur)
        }
        175 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.gamma_transferred.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.gamma_transferred.origin_coldkey)
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.gamma_transferred.destination_coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_81(cur, child, &raw mut (*out).value.gamma_transferred.origin_hotkey)
            }?;
            cur = unsafe {
                decode_type_81(
                    cur,
                    child,
                    &raw mut (*out).value.gamma_transferred.destination_hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_76(cur, child, &raw mut (*out).value.gamma_transferred.amount)
            }?;
            Ok(cur)
        }
        176 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_disassociated.coldkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.hotkey_disassociated.hotkey)
            }?;
            Ok(cur)
        }
        177 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.pool_liquidity_tax_bps_set) }
        }
        178 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.pool_liquidity_taxed.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.pool_liquidity_taxed.start_block)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.pool_liquidity_taxed.end_block)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.pool_liquidity_taxed.tao_burned)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.pool_liquidity_taxed.alpha_burned)
            }?;
            Ok(cur)
        }
        179 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_7(rest, child, &raw mut (*out).value.staker_yield_half_life_blocks_set)
            }
        }
        180 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_82(rest, child, &raw mut (*out).value.tao_removal_mode_set) }
        }
        181 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.staker_yield_sample.netuid)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.staker_yield_sample.paid)
            }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.staker_yield_sample.stake)
            }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.staker_yield_sample.instant_bps)
            }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.staker_yield_sample.ema_bps)
            }?;
            Ok(cur)
        }
        182 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.lending_buy_long_lock_reduced.coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.lending_buy_long_lock_reduced.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.lending_buy_long_lock_reduced.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_44(
                    cur,
                    child,
                    &raw mut (*out).value.lending_buy_long_lock_reduced.amount,
                )
            }?;
            Ok(cur)
        }
        183 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_owner_remark.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.subnet_owner_remark.owner)
            }?;
            cur = unsafe {
                decode_type_15(cur, child, &raw mut (*out).value.subnet_owner_remark.remark)
            }?;
            Ok(cur)
        }
        184 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.basket_redeemed.hotkey) }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_redeemed.coldkey)
            }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.basket_redeemed.shares) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.basket_redeemed.tao) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.basket_redeemed.remaining_shares)
            }?;
            Ok(cur)
        }
        185 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.coldkey_swap_allowed_from_set.destination_coldkey,
                )
            }?;
            cur = unsafe {
                decode_type_81(
                    cur,
                    child,
                    &raw mut (*out).value.coldkey_swap_allowed_from_set.source_coldkey,
                )
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_42<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::subtensor::weights::NetUid,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = support::take_chunk::<2>(input)?;
    unsafe { (&raw mut (*out).value).write_unaligned(u16::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_43<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u16,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<2>(input)?;
    unsafe { out.write_unaligned(u16::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_44<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_45<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::subtensor::weights::NetUidStorageIndex,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = support::take_chunk::<2>(input)?;
    unsafe { (&raw mut (*out).value).write_unaligned(u16::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_46<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut i16,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<2>(input)?;
    unsafe { out.write_unaligned(i16::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_47<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerU16,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_48<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultUnitDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_49<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut (),
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let _ = out;
    Ok(input)
}

pub unsafe fn decode_type_50<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64AccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_51(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530003u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_51<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64AccountId32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_52<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorH256Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_14(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530004u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_53<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNetUidCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_54(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530005u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_54<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::subtensor::weights::NetUid,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u16, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out).value).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_55<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::evm::H160,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = support::take_chunk::<20>(input)?;
    unsafe { (&raw mut (*out).bytes).write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_56<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 20],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<20>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_57<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU32,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_58<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAlphaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_44(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530006u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_59<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubstrateFixedU128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).bits) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_70<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetIdentityV3,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_71(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_71<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetIdentityV3,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).subnet_name) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).github_repo) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).subnet_contact) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).subnet_url) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).discord) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).description) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).logo_url) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).additional) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_72<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorConsensusMode,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_73<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEpochConsensus,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_74<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_7(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530007u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_75<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptGammaBalance,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_76(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_76<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGammaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_77<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_78<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_79(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530008u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_79<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_80<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMechId,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_81<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptAccountId32,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_82<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTaoRemovalMode,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_83<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorUtilityEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.batch_interrupted.index)
            }?;
            cur = unsafe {
                decode_type_27(cur, child, &raw mut (*out).value.batch_interrupted.error)
            }?;
            Ok(cur)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.item_failed) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_48(rest, child, &raw mut (*out).value.dispatched_as) }
        }
        6 => {
            let _ = depth;
            Ok(rest)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.if_else_fallback_called) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_84<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSudoEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_48(rest, child, &raw mut (*out).value.sudid) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_81(cur, child, &raw mut (*out).value.key_changed.old) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.key_changed.new_) }?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_48(rest, child, &raw mut (*out).value.sudo_as_done) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_85<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMultisigEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.new_multisig.approving) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.new_multisig.multisig) }?;
            cur =
                unsafe { decode_type_1(cur, child, &raw mut (*out).value.new_multisig.call_hash) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.multisig_approval.approving)
            }?;
            cur = unsafe {
                decode_type_86(cur, child, &raw mut (*out).value.multisig_approval.timepoint)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.multisig_approval.multisig)
            }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.multisig_approval.call_hash)
            }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.multisig_executed.approving)
            }?;
            cur = unsafe {
                decode_type_86(cur, child, &raw mut (*out).value.multisig_executed.timepoint)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.multisig_executed.multisig)
            }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.multisig_executed.call_hash)
            }?;
            cur = unsafe {
                decode_type_48(cur, child, &raw mut (*out).value.multisig_executed.result)
            }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.multisig_cancelled.cancelling)
            }?;
            cur = unsafe {
                decode_type_86(cur, child, &raw mut (*out).value.multisig_cancelled.timepoint)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.multisig_cancelled.multisig)
            }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.multisig_cancelled.call_hash)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.deposit_poked.who) }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.deposit_poked.call_hash)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.deposit_poked.old_deposit)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.deposit_poked.new_deposit)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_86<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTimepoint,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).height) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).index) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_87<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPreimageEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_14(rest, child, &raw mut (*out).value.noted) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_14(rest, child, &raw mut (*out).value.requested) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_14(rest, child, &raw mut (*out).value.cleared) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_88<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSchedulerEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.scheduled.when) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.scheduled.index) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.canceled.when) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.canceled.index) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_89(cur, child, &raw mut (*out).value.dispatched.task) }?;
            cur = unsafe { decode_type_90(cur, child, &raw mut (*out).value.dispatched.id) }?;
            cur = unsafe { decode_type_48(cur, child, &raw mut (*out).value.dispatched.result) }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_89(cur, child, &raw mut (*out).value.retry_set.task) }?;
            cur = unsafe { decode_type_90(cur, child, &raw mut (*out).value.retry_set.id) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.retry_set.period) }?;
            cur = unsafe { decode_type_2(cur, child, &raw mut (*out).value.retry_set.retries) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_89(cur, child, &raw mut (*out).value.retry_cancelled.task) }?;
            cur = unsafe { decode_type_90(cur, child, &raw mut (*out).value.retry_cancelled.id) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_89(cur, child, &raw mut (*out).value.call_unavailable.task) }?;
            cur = unsafe { decode_type_90(cur, child, &raw mut (*out).value.call_unavailable.id) }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_89(cur, child, &raw mut (*out).value.periodic_failed.task) }?;
            cur = unsafe { decode_type_90(cur, child, &raw mut (*out).value.periodic_failed.id) }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_89(cur, child, &raw mut (*out).value.retry_failed.task) }?;
            cur = unsafe { decode_type_90(cur, child, &raw mut (*out).value.retry_failed.id) }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_89(cur, child, &raw mut (*out).value.permanently_overweight.task)
            }?;
            cur = unsafe {
                decode_type_90(cur, child, &raw mut (*out).value.permanently_overweight.id)
            }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.agenda_incomplete) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_89<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU32U32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_90<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBytes32,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_91<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorProxyEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_48(rest, child, &raw mut (*out).value.proxy_executed) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.pure_created.pure) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.pure_created.who) }?;
            cur = unsafe {
                decode_type_92(cur, child, &raw mut (*out).value.pure_created.proxy_type)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.pure_created.disambiguation_index)
            }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.pure_killed.pure) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.pure_killed.spawner) }?;
            cur = unsafe {
                decode_type_92(cur, child, &raw mut (*out).value.pure_killed.proxy_type)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.pure_killed.disambiguation_index)
            }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.announced.real) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.announced.proxy) }?;
            cur = unsafe { decode_type_14(cur, child, &raw mut (*out).value.announced.call_hash) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.proxy_added.delegator) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.proxy_added.delegatee) }?;
            cur = unsafe {
                decode_type_92(cur, child, &raw mut (*out).value.proxy_added.proxy_type)
            }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.proxy_added.delay) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.proxy_removed.delegator)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.proxy_removed.delegatee)
            }?;
            cur = unsafe {
                decode_type_92(cur, child, &raw mut (*out).value.proxy_removed.proxy_type)
            }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.proxy_removed.delay) }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.deposit_poked.who) }?;
            cur = unsafe { decode_type_93(cur, child, &raw mut (*out).value.deposit_poked.kind) }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.deposit_poked.old_deposit)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.deposit_poked.new_deposit)
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.real_pays_fee_set.real) }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.real_pays_fee_set.delegate)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.real_pays_fee_set.pays_fee)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_92<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyType,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_93<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDepositKind,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_94<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCommitmentsEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.commitment.netuid) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.commitment.who) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.timelock_commitment.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.timelock_commitment.who)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.timelock_commitment.reveal_round)
            }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.commitment_revealed.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.commitment_revealed.who)
            }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.commitment_reveal_failed.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.commitment_reveal_failed.who)
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.commitment_reveal_failed.reveal_round,
                )
            }?;
            cur = unsafe {
                decode_type_95(cur, child, &raw mut (*out).value.commitment_reveal_failed.error)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.commitment_burned.netuid)
            }?;
            cur = unsafe {
                decode_type_80(cur, child, &raw mut (*out).value.commitment_burned.mecid)
            }?;
            cur = unsafe {
                decode_type_2(cur, child, &raw mut (*out).value.commitment_burned.channel)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.commitment_burned.hotkey)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.commitment_burned.coldkey)
            }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.commitment_burned.tao) }?;
            cur = unsafe {
                decode_type_44(cur, child, &raw mut (*out).value.commitment_burned.alpha_recycled)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.commitment_burned.new_price)
            }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.commitment_burned.seq) }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.commitment_burned.content_hash)
            }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.channel_commitment_revealed.netuid)
            }?;
            cur = unsafe {
                decode_type_80(cur, child, &raw mut (*out).value.channel_commitment_revealed.mecid)
            }?;
            cur = unsafe {
                decode_type_2(cur, child, &raw mut (*out).value.channel_commitment_revealed.channel)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.channel_commitment_revealed.hotkey)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_95<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRevealFailure,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_96<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAdminUtilsEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_97(cur, child, &raw mut (*out).value.precompile_updated.precompile_id)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.precompile_updated.enabled)
            }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.yuma3_enable_toggled.netuid)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.yuma3_enable_toggled.enabled)
            }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.bonds_reset_toggled.netuid)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.bonds_reset_toggled.enabled)
            }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.burn_half_life_set.netuid)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.burn_half_life_set.burn_half_life)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.burn_increase_mult_set.netuid)
            }?;
            cur = unsafe {
                decode_type_59(
                    cur,
                    child,
                    &raw mut (*out).value.burn_increase_mult_set.burn_increase_mult,
                )
            }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_emission_enabled_set.netuid)
            }?;
            cur = unsafe {
                decode_type_10(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_emission_enabled_set.enabled,
                )
            }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.collateral_lock_share_set.netuid)
            }?;
            cur = unsafe {
                decode_type_43(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_lock_share_set.lock_share,
                )
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.collateral_drain_ratio_set.netuid)
            }?;
            cur = unsafe {
                decode_type_59(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_drain_ratio_set.drain_ratio,
                )
            }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_43(rest, child, &raw mut (*out).value.basket_concentration_cap_set)
            }
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.basket_trading_toggled) }
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.basket_trading_frozen_set.hotkey)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.basket_trading_frozen_set.frozen)
            }?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_43(rest, child, &raw mut (*out).value.basket_daily_turnover_cap_set)
            }
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.basket_liquidity_cap_set) }
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.basket_claim_dust_set.row_cap_rao)
            }?;
            cur = unsafe {
                decode_type_43(cur, child, &raw mut (*out).value.basket_claim_dust_set.row_bps)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.basket_claim_dust_set.slice_rao)
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.basket_claim_dust_set.forfeit_cap_rao,
                )
            }?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.basket_min_trade_tao_set) }
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.hashed_accounts_toggled) }
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_81(rest, child, &raw mut (*out).value.tao_usd_price_oracle_set) }
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.subnet_gamma_enabled_set.netuid)
            }?;
            cur = unsafe {
                decode_type_10(cur, child, &raw mut (*out).value.subnet_gamma_enabled_set.enabled)
            }?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.gamma_enabled_set) }
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_6(
                    rest,
                    child,
                    &raw mut (*out).value.hashed_account_registration_deposit_set,
                )
            }
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_gamma_emission_whitelisted_set.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_10(
                    cur,
                    child,
                    &raw mut (*out).value.subnet_gamma_emission_whitelisted_set.whitelisted,
                )
            }?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_43(rest, child, &raw mut (*out).value.basket_trade_max_slippage_bps_set)
            }
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_7(rest, child, &raw mut (*out).value.basket_trade_refill_blocks_set)
            }
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_98(rest, child, &raw mut (*out).value.basket_trade_price_reference_set)
            }
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_7(
                    rest,
                    child,
                    &raw mut (*out).value.subnet_emission_weights_rate_limit_set,
                )
            }
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_authority_registered.account)
            }?;
            cur = unsafe {
                decode_type_36(cur, child, &raw mut (*out).value.pq_authority_registered.aura)
            }?;
            cur = unsafe {
                decode_type_36(cur, child, &raw mut (*out).value.pq_authority_registered.grandpa)
            }?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_99(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_activated.aura_from_slot,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_activated.grandpa_from_set_id,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_activated.grandpa_change_delay,
                )
            }?;
            Ok(cur)
        }
        27 => {
            let _ = depth;
            Ok(rest)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_99(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_force_activated.aura_from_slot,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_force_activated.grandpa_from_set_id,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_force_activated.grandpa_change_delay,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.pq_consensus_force_activated.median_last_finalized,
                )
            }?;
            Ok(cur)
        }
        29 => {
            let _ = depth;
            Ok(rest)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_36(rest, child, &raw mut (*out).value.pq_authority_removed) }
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.commit_burn_config_set.netuid)
            }?;
            cur = unsafe {
                decode_type_80(cur, child, &raw mut (*out).value.commit_burn_config_set.mecid)
            }?;
            cur = unsafe {
                decode_type_2(cur, child, &raw mut (*out).value.commit_burn_config_set.channel)
            }?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_decay_rate_set) }
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_maturity_rate_set) }
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_cover_cap_bps_set) }
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_short_min_hold_set) }
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_pending_cover_bps_set) }
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_burn_bonus_bps_set) }
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_59(rest, child, &raw mut (*out).value.flow_gate_temperature_set) }
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_59(rest, child, &raw mut (*out).value.flow_price_maturity_lambda_set)
            }
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.price_gate_enabled_set) }
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_lock_bonus_bps_set) }
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.flow_price_liquidity_k_set) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_97<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPrecompileEnum,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_98<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketTradePriceReference,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_99<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSlot,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_100<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSafeModeEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.entered) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extended) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_101(rest, child, &raw mut (*out).value.exited) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.deposit_placed.account) }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.deposit_placed.amount) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.deposit_released.account)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.deposit_released.amount)
            }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.deposit_slashed.account)
            }?;
            cur =
                unsafe { decode_type_6(cur, child, &raw mut (*out).value.deposit_slashed.amount) }?;
            Ok(cur)
        }
        6 => {
            let _ = depth;
            Ok(rest)
        }
        7 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_101<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSafeModeExitReason,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_102<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEthereumEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_55(cur, child, &raw mut (*out).value.executed.from) }?;
            cur = unsafe { decode_type_55(cur, child, &raw mut (*out).value.executed.to) }?;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.executed.transaction_hash)
            }?;
            cur =
                unsafe { decode_type_103(cur, child, &raw mut (*out).value.executed.exit_reason) }?;
            cur = unsafe { decode_type_15(cur, child, &raw mut (*out).value.executed.extra_data) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_103<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEvmCoreExitReason,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_104(rest, child, &raw mut (*out).value.succeed) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_105(rest, child, &raw mut (*out).value.error) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_109(rest, child, &raw mut (*out).value.revert) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_110(rest, child, &raw mut (*out).value.fatal) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_104<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExitSucceed,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_105<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExitError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        4 => {
            let _ = depth;
            Ok(rest)
        }
        5 => {
            let _ = depth;
            Ok(rest)
        }
        6 => {
            let _ = depth;
            Ok(rest)
        }
        7 => {
            let _ = depth;
            Ok(rest)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_106(rest, child, &raw mut (*out).value.invalid_code) }
        }
        8 => {
            let _ = depth;
            Ok(rest)
        }
        9 => {
            let _ = depth;
            Ok(rest)
        }
        10 => {
            let _ = depth;
            Ok(rest)
        }
        11 => {
            let _ = depth;
            Ok(rest)
        }
        12 => {
            let _ = depth;
            Ok(rest)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_107(rest, child, &raw mut (*out).value.other) }
        }
        14 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_106<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOpcode,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_107<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_108(input, child, out) }
}

pub unsafe fn decode_type_108<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::decode_str(input)?;
    unsafe { out.write_unaligned(support::slice_from_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_109<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExitRevert,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_110<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExitFatal,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_105(rest, child, &raw mut (*out).value.call_error_as_fatal) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_107(rest, child, &raw mut (*out).value.other) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_111<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEvmEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_112(rest, child, &raw mut (*out).value.log) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value.created) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value.created_failed) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value.executed) }
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value.executed_failed) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_112<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLog,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).address) }?;
    rest = unsafe { decode_type_52(rest, child, &raw mut (*out).topics) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).data) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_113<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBaseFeeEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_114(rest, child, &raw mut (*out).value.new_base_fee_per_gas) }
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_116(rest, child, &raw mut (*out).value.new_elasticity) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_114<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::scale::U256,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = support::take_chunk::<32>(input)?;
    unsafe { (&raw mut (*out).bytes).write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_116<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPermill,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_117<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDrandEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_74(rest, child, &raw mut (*out).value.new_pulse) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.set_oldest_stored_round) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_118<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCrowdloanEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.created.crowdloan_id) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.created.creator) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.created.end) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.created.cap) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.contributed.crowdloan_id)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.contributed.contributor)
            }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.contributed.amount) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_4(cur, child, &raw mut (*out).value.withdrew.crowdloan_id) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.withdrew.contributor) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.withdrew.amount) }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.partially_refunded) }
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.all_refunded) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.finalized) }
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.dissolved) }
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.min_contribution_updated.crowdloan_id,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.min_contribution_updated.new_min_contribution,
                )
            }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.end_updated.crowdloan_id)
            }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.end_updated.new_end) }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.cap_updated.crowdloan_id)
            }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.cap_updated.new_cap) }?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.max_contribution_updated.crowdloan_id,
                )
            }?;
            cur = unsafe {
                decode_type_119(
                    cur,
                    child,
                    &raw mut (*out).value.max_contribution_updated.new_max_contribution,
                )
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_119<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_6(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_120<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorSwapEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.fee_rate_set.netuid) }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.fee_rate_set.rate) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value.default_fee_rate_set) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_121<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractsEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.instantiated.deployer) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.instantiated.contract) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.terminated.contract) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.terminated.beneficiary) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_14(cur, child, &raw mut (*out).value.code_stored.code_hash) }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.code_stored.deposit_held)
            }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.code_stored.uploader) }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.contract_emitted.contract)
            }?;
            cur =
                unsafe { decode_type_15(cur, child, &raw mut (*out).value.contract_emitted.data) }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.code_removed.code_hash)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.code_removed.deposit_released)
            }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.code_removed.remover) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.contract_code_updated.contract)
            }?;
            cur = unsafe {
                decode_type_14(
                    cur,
                    child,
                    &raw mut (*out).value.contract_code_updated.new_code_hash,
                )
            }?;
            cur = unsafe {
                decode_type_14(
                    cur,
                    child,
                    &raw mut (*out).value.contract_code_updated.old_code_hash,
                )
            }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_122(cur, child, &raw mut (*out).value.called.caller) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.called.contract) }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.delegate_called.contract)
            }?;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.delegate_called.code_hash)
            }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.storage_deposit_transferred_and_held.from,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.storage_deposit_transferred_and_held.to,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.storage_deposit_transferred_and_held.amount,
                )
            }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.storage_deposit_transferred_and_released.from,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.storage_deposit_transferred_and_released.to,
                )
            }?;
            cur = unsafe {
                decode_type_6(
                    cur,
                    child,
                    &raw mut (*out).value.storage_deposit_transferred_and_released.amount,
                )
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_122<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOrigin,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.signed_) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_124<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorShieldEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.encrypted_submitted.id)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.encrypted_submitted.who)
            }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_4(cur, child, &raw mut (*out).value.extrinsic_stored.index) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.extrinsic_stored.who) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extrinsic_decode_failed) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.extrinsic_dispatch_failed.index)
            }?;
            cur = unsafe {
                decode_type_27(cur, child, &raw mut (*out).value.extrinsic_dispatch_failed.error)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extrinsic_dispatched) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extrinsic_expired) }
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extrinsic_postponed) }
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_4(rest, child, &raw mut (*out).value.max_pending_extrinsics_number_set)
            }
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.on_initialize_weight_set) }
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extrinsic_lifetime_set) }
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.max_extrinsic_weight_set) }
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.extrinsic_weight_exceeded) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_125<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLimitOrdersEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.order_executed.order_id)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.order_executed.signer) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.order_executed.netuid) }?;
            cur = unsafe {
                decode_type_126(cur, child, &raw mut (*out).value.order_executed.order_type)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.order_executed.amount_in)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.order_executed.amount_out)
            }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.order_skipped.order_id)
            }?;
            cur =
                unsafe { decode_type_27(cur, child, &raw mut (*out).value.order_skipped.reason) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.order_cancelled.order_id)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.order_cancelled.signer) }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.group_execution_summary.netuid)
            }?;
            cur = unsafe {
                decode_type_127(cur, child, &raw mut (*out).value.group_execution_summary.net_side)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.group_execution_summary.net_amount)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.group_execution_summary.actual_out)
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.group_execution_summary.executed_count,
                )
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_10(
                    rest,
                    child,
                    &raw mut (*out).value.limit_orders_pallet_status_changed,
                )
            }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.linked_output_recorded.order_id)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.linked_output_recorded.signer)
            }?;
            cur = unsafe {
                decode_type_128(cur, child, &raw mut (*out).value.linked_output_recorded.asset)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.linked_output_recorded.total)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.linked_output_recorded.expires_at)
            }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.linked_output_consumed.provider)
            }?;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.linked_output_consumed.consumer)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.linked_output_consumed.amount)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.linked_output_consumed.undrawn)
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.linked_output_pruned.order_id)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.linked_output_pruned.total)
            }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_14(cur, child, &raw mut (*out).value.order_approved.order_id)
            }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.order_approved.signer) }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.order_approved.nonce) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_126<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOrderType,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_127<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOrderSide,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_128<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLinkedAsset,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.alpha.netuid) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.alpha.hotkey) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_129<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorHashedAccountsEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.registered.account) }?;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.registered.sponsor) }?;
            cur = unsafe { decode_type_6(cur, child, &raw mut (*out).value.registered.deposit) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.registered_ml_dsa.account)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.registered_ml_dsa.sponsor)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.registered_ml_dsa.deposit)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.derived_protected.account)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.derived_protected.sponsor)
            }?;
            cur = unsafe {
                decode_type_6(cur, child, &raw mut (*out).value.derived_protected.deposit)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_130<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqKeysEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.pq_key_bound.account) }?;
            cur =
                unsafe { decode_type_131(cur, child, &raw mut (*out).value.pq_key_bound.scheme) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_55(cur, child, &raw mut (*out).value.pq_h160_bound.address) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.pq_h160_bound.account) }?;
            cur =
                unsafe { decode_type_131(cur, child, &raw mut (*out).value.pq_h160_bound.scheme) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.ec_freeze_changed) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_commitment_bound.account)
            }?;
            cur = unsafe {
                decode_type_132(cur, child, &raw mut (*out).value.pq_commitment_bound.commitment)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_55(cur, child, &raw mut (*out).value.pq_h160_commitment_bound.address)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_h160_commitment_bound.account)
            }?;
            cur = unsafe {
                decode_type_132(
                    cur,
                    child,
                    &raw mut (*out).value.pq_h160_commitment_bound.commitment,
                )
            }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_key_revealed.account)
            }?;
            cur = unsafe {
                decode_type_131(cur, child, &raw mut (*out).value.pq_key_revealed.scheme)
            }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_55(cur, child, &raw mut (*out).value.pq_h160_key_revealed.address)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_h160_key_revealed.account)
            }?;
            cur = unsafe {
                decode_type_131(cur, child, &raw mut (*out).value.pq_h160_key_revealed.scheme)
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_key_recovered.account)
            }?;
            cur = unsafe {
                decode_type_131(cur, child, &raw mut (*out).value.pq_key_recovered.scheme)
            }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_55(cur, child, &raw mut (*out).value.pq_h160_recovered.address)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.pq_h160_recovered.account)
            }?;
            cur = unsafe {
                decode_type_131(cur, child, &raw mut (*out).value.pq_h160_recovered.scheme)
            }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.account_migrated.account)
            }?;
            cur = unsafe {
                decode_type_134(cur, child, &raw mut (*out).value.account_migrated.scheme)
            }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.account_migrated.initial_commitment)
            }?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_55(cur, child, &raw mut (*out).value.h160_migrated.address) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.h160_migrated.account) }?;
            cur =
                unsafe { decode_type_134(cur, child, &raw mut (*out).value.h160_migrated.scheme) }?;
            cur = unsafe {
                decode_type_1(cur, child, &raw mut (*out).value.h160_migrated.initial_commitment)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_131<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqScheme,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_132<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorKeyCommitment,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_133(rest, child, &raw mut (*out).alg) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).hash) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_133<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorKeyAlg,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_134<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorScheme,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        1 | 3 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_135<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLendingEvent,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.is_shorting_enabled_set) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_136(cur, child, &raw mut (*out).value.short_params_set.old) }?;
            cur = unsafe {
                decode_type_136(cur, child, &raw mut (*out).value.short_params_set.new_)
            }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_137(cur, child, &raw mut (*out).value.lending_params_set.old)
            }?;
            cur = unsafe {
                decode_type_137(cur, child, &raw mut (*out).value.lending_params_set.new_)
            }?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.position_opened.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.position_opened.netuid)
            }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.position_opened.q) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.position_opened.proceeds)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.position_opened.collateral)
            }?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.position_closed.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.position_closed.netuid)
            }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.position_closed.alpha) }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.position_closed.cost) }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.position_closed.refund) }?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.interest_charged.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.interest_charged.netuid)
            }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.interest_charged.tao) }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.interest_charged.rate_bps)
            }?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.short_defaulted.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.short_defaulted.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_defaulted.alpha_bought)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_defaulted.tao_spent)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_defaulted.tao_to_pool)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_defaulted.residual_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_defaulted.residual_burned)
            }?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.short_expired.who) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.short_expired.netuid) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_expired.alpha_bought)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_expired.tao_spent)
            }?;
            cur = unsafe { decode_type_7(cur, child, &raw mut (*out).value.short_expired.refund) }?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.short_overdue.who) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.short_overdue.netuid) }?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_settled_on_dissolution.who)
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.short_settled_on_dissolution.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_59(cur, child, &raw mut (*out).value.short_settled_on_dissolution.price)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_settled_on_dissolution.paid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_settled_on_dissolution.refund)
            }?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.position_rekeyed.old) }?;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.position_rekeyed.new_) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.position_rekeyed.netuid)
            }?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.is_longing_enabled_set) }
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.is_buy_longing_enabled_set) }
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.buy_long_opened.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.buy_long_opened.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_opened.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_opened.lifted_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_opened.collateral_locked)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_opened.alpha_bought)
            }?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.buy_long_closed.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.buy_long_closed.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_closed.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_closed.alpha_sold)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_closed.collateral_returned)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_closed.interest_burned)
            }?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_0(cur, child, &raw mut (*out).value.buy_long_defaulted.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.buy_long_defaulted.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_defaulted.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_defaulted.lifted_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_defaulted.alpha_kept)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_defaulted.alpha_refunded)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_defaulted.tao_burned)
            }?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.buy_long_expired.who) }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.buy_long_expired.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_expired.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_expired.lifted_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_expired.alpha_kept)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_expired.alpha_refunded)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.buy_long_expired.tao_burned)
            }?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_138(cur, child, &raw mut (*out).value.long_params_set.old) }?;
            cur =
                unsafe { decode_type_138(cur, child, &raw mut (*out).value.long_params_set.new_) }?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_139(rest, child, &raw mut (*out).value.short_funding_set) }
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.short_yield_per_root_proportion_set.old,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.short_yield_per_root_proportion_set.new_,
                )
            }?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.long_yield_per_root_proportion_set.old,
                )
            }?;
            cur = unsafe {
                decode_type_4(
                    cur,
                    child,
                    &raw mut (*out).value.long_yield_per_root_proportion_set.new_,
                )
            }?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.short_lifted.who) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.short_lifted.netuid) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_lifted.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_lifted.lifted_alpha)
            }?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_lift_returned.who)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.short_lift_returned.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_lift_returned.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_lift_returned.alpha_returned)
            }?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_returned_to_owner_hotkey.who,
                )
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_returned_to_owner_hotkey.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_returned_to_owner_hotkey.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_returned_to_owner_hotkey.owner_hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.collateral_returned_to_owner_hotkey.alpha,
                )
            }?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.collateral_return_refused.who)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.collateral_return_refused.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.collateral_return_refused.hotkey)
            }?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.long_opened.who) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.long_opened.netuid) }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.long_opened.lifted_tao) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_opened.lifted_alpha)
            }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.long_opened.collateral) }?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.long_closed.who) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.long_closed.netuid) }?;
            cur =
                unsafe { decode_type_7(cur, child, &raw mut (*out).value.long_closed.lifted_tao) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_closed.lifted_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_closed.interest_burned)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_closed.collateral_returned)
            }?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.long_interest_charged.who)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.long_interest_charged.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_interest_charged.burned)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_interest_charged.alpha_sold)
            }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.long_interest_charged.rate_bps)
            }?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.long_defaulted.who) }?;
            cur =
                unsafe { decode_type_42(cur, child, &raw mut (*out).value.long_defaulted.netuid) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_defaulted.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_defaulted.lifted_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_defaulted.alpha_kept)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_defaulted.alpha_refunded)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_defaulted.tao_burned)
            }?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.long_expired.who) }?;
            cur = unsafe { decode_type_42(cur, child, &raw mut (*out).value.long_expired.netuid) }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_expired.lifted_tao)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_expired.lifted_alpha)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_expired.alpha_kept)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_expired.alpha_refunded)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_expired.tao_burned)
            }?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.long_settled_on_dissolution.who)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.long_settled_on_dissolution.netuid)
            }?;
            cur = unsafe {
                decode_type_59(cur, child, &raw mut (*out).value.long_settled_on_dissolution.price)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_settled_on_dissolution.paid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.long_settled_on_dissolution.refund)
            }?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_squeeze_burned.who)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.short_squeeze_burned.netuid)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_squeeze_burned.tao)
            }?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_root_collateral_locked.who)
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.short_root_collateral_locked.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_root_collateral_locked.hotkey)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_root_collateral_locked.locked)
            }?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_root_collateral_drawn.who)
            }?;
            cur = unsafe {
                decode_type_42(cur, child, &raw mut (*out).value.short_root_collateral_drawn.netuid)
            }?;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_root_collateral_drawn.hotkey)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.short_root_collateral_drawn.drawn)
            }?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_0(cur, child, &raw mut (*out).value.short_root_collateral_released.who)
            }?;
            cur = unsafe {
                decode_type_42(
                    cur,
                    child,
                    &raw mut (*out).value.short_root_collateral_released.netuid,
                )
            }?;
            cur = unsafe {
                decode_type_0(
                    cur,
                    child,
                    &raw mut (*out).value.short_root_collateral_released.hotkey,
                )
            }?;
            cur = unsafe {
                decode_type_7(
                    cur,
                    child,
                    &raw mut (*out).value.short_root_collateral_released.released,
                )
            }?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe {
                decode_type_4(rest, child, &raw mut (*out).value.max_positions_per_holder_set)
            }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_136<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorShortParams,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).cover_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).max_short_share_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).max_short_duration_blocks) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_137<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLendingParams,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).min_notional) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).apr_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).yield_margin_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rate_cap_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).charge_interval_blocks) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_138<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongParams,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).dump_cover_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).max_long_share_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).max_long_duration_blocks) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).apr_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rate_cap_bps) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_139<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorShortKind,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_140<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPhase,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_4(rest, child, &raw mut (*out).value.apply_extrinsic) }
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_141<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU32U32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_89(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353000Au32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_142<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLastRuntimeUpgradeInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_143(rest, child, &raw mut (*out).spec_version) }?;
    rest = unsafe { decode_type_107(rest, child, &raw mut (*out).spec_name) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_143<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u32,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u32, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out)).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_144<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCodeUpgradeAuthorization,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).code_hash) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).check_version) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_148<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBytesCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_15(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530036u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_149<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBlockWeights,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).base_block) }?;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).max_block) }?;
    rest = unsafe { decode_type_150(rest, child, &raw mut (*out).per_class) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_150<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerDispatchClassWeightsPerClass,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_151(rest, child, &raw mut (*out).normal) }?;
    rest = unsafe { decode_type_151(rest, child, &raw mut (*out).operational) }?;
    rest = unsafe { decode_type_151(rest, child, &raw mut (*out).mandatory) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_151<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorWeightsPerClass,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).base_extrinsic) }?;
    rest = unsafe { decode_type_152(rest, child, &raw mut (*out).max_extrinsic) }?;
    rest = unsafe { decode_type_152(rest, child, &raw mut (*out).max_total) }?;
    rest = unsafe { decode_type_152(rest, child, &raw mut (*out).reserved) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_152<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptWeight,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_12(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_153<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBlockLength,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_154(rest, child, &raw mut (*out).max) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_154<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerDispatchClassU32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).normal) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).operational) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).mandatory) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_155<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRuntimeDbWeight,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).read) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).write) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_156<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRuntimeVersion,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_107(rest, child, &raw mut (*out).spec_name) }?;
    rest = unsafe { decode_type_107(rest, child, &raw mut (*out).impl_name) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).authoring_version) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).spec_version) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).impl_version) }?;
    rest = unsafe { decode_type_157(rest, child, &raw mut (*out).apis) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).transaction_version) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).system_version) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_157<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8U32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_158(input, child, out) }
}

pub unsafe fn decode_type_158<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8U32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_159(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353000Bu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_159<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8U32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_160<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 8],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<8>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_161<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSystemError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_171<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 64],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<64>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_182<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u64, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out).value).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_183<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_0(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530012u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_186<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_43(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530015u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_188<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_189(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353003Fu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_189<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U16,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_190<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u16,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u16, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out)).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_191<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_13(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353004Au32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_192<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_194<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptNetUid,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_42(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_195<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 65],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<65>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_196<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPercent,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_198<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNetUidCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_42(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530013u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_202<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU64,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_205<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOriginCaller,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_206(rest, child, &raw mut (*out).value.system) }
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_207(rest, child, &raw mut (*out).value.ethereum) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_206<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDispatchRawOrigin,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_0(rest, child, &raw mut (*out).value.signed_) }
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_207<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEthereumRawOrigin,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value.ethereum_transaction) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_213<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleU32U32,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_89(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_217<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCommitmentInfoView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_218(rest, child, &raw mut (*out).fields) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_218<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDataCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_345(input, child, out) }
}

pub unsafe fn decode_type_219<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorData,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok(rest)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_221(rest, child, &raw mut (*out).value.raw1) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_222(rest, child, &raw mut (*out).value.raw2) }
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_223(rest, child, &raw mut (*out).value.raw3) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_19(rest, child, &raw mut (*out).value.raw4) }
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_224(rest, child, &raw mut (*out).value.raw5) }
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_225(rest, child, &raw mut (*out).value.raw6) }
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_226(rest, child, &raw mut (*out).value.raw7) }
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_160(rest, child, &raw mut (*out).value.raw8) }
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_227(rest, child, &raw mut (*out).value.raw9) }
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_228(rest, child, &raw mut (*out).value.raw10) }
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_229(rest, child, &raw mut (*out).value.raw11) }
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_230(rest, child, &raw mut (*out).value.raw12) }
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_231(rest, child, &raw mut (*out).value.raw13) }
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_232(rest, child, &raw mut (*out).value.raw14) }
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_233(rest, child, &raw mut (*out).value.raw15) }
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_234(rest, child, &raw mut (*out).value.raw16) }
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_235(rest, child, &raw mut (*out).value.raw17) }
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_236(rest, child, &raw mut (*out).value.raw18) }
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_237(rest, child, &raw mut (*out).value.raw19) }
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_56(rest, child, &raw mut (*out).value.raw20) }
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_238(rest, child, &raw mut (*out).value.raw21) }
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_239(rest, child, &raw mut (*out).value.raw22) }
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_240(rest, child, &raw mut (*out).value.raw23) }
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_241(rest, child, &raw mut (*out).value.raw24) }
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_242(rest, child, &raw mut (*out).value.raw25) }
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_243(rest, child, &raw mut (*out).value.raw26) }
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_244(rest, child, &raw mut (*out).value.raw27) }
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_245(rest, child, &raw mut (*out).value.raw28) }
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_246(rest, child, &raw mut (*out).value.raw29) }
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_247(rest, child, &raw mut (*out).value.raw30) }
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_248(rest, child, &raw mut (*out).value.raw31) }
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value.raw32) }
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_249(rest, child, &raw mut (*out).value.raw33) }
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_250(rest, child, &raw mut (*out).value.raw34) }
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_251(rest, child, &raw mut (*out).value.raw35) }
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_252(rest, child, &raw mut (*out).value.raw36) }
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_253(rest, child, &raw mut (*out).value.raw37) }
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_254(rest, child, &raw mut (*out).value.raw38) }
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_255(rest, child, &raw mut (*out).value.raw39) }
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_256(rest, child, &raw mut (*out).value.raw40) }
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_257(rest, child, &raw mut (*out).value.raw41) }
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_258(rest, child, &raw mut (*out).value.raw42) }
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_259(rest, child, &raw mut (*out).value.raw43) }
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_260(rest, child, &raw mut (*out).value.raw44) }
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_261(rest, child, &raw mut (*out).value.raw45) }
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_262(rest, child, &raw mut (*out).value.raw46) }
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_263(rest, child, &raw mut (*out).value.raw47) }
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_264(rest, child, &raw mut (*out).value.raw48) }
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_265(rest, child, &raw mut (*out).value.raw49) }
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_266(rest, child, &raw mut (*out).value.raw50) }
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_267(rest, child, &raw mut (*out).value.raw51) }
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_268(rest, child, &raw mut (*out).value.raw52) }
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_269(rest, child, &raw mut (*out).value.raw53) }
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_270(rest, child, &raw mut (*out).value.raw54) }
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_271(rest, child, &raw mut (*out).value.raw55) }
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_272(rest, child, &raw mut (*out).value.raw56) }
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_273(rest, child, &raw mut (*out).value.raw57) }
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_274(rest, child, &raw mut (*out).value.raw58) }
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_275(rest, child, &raw mut (*out).value.raw59) }
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_276(rest, child, &raw mut (*out).value.raw60) }
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_277(rest, child, &raw mut (*out).value.raw61) }
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_278(rest, child, &raw mut (*out).value.raw62) }
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_279(rest, child, &raw mut (*out).value.raw63) }
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_171(rest, child, &raw mut (*out).value.raw64) }
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_195(rest, child, &raw mut (*out).value.raw65) }
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_280(rest, child, &raw mut (*out).value.raw66) }
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_281(rest, child, &raw mut (*out).value.raw67) }
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_282(rest, child, &raw mut (*out).value.raw68) }
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_283(rest, child, &raw mut (*out).value.raw69) }
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_284(rest, child, &raw mut (*out).value.raw70) }
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_285(rest, child, &raw mut (*out).value.raw71) }
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_286(rest, child, &raw mut (*out).value.raw72) }
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_287(rest, child, &raw mut (*out).value.raw73) }
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_288(rest, child, &raw mut (*out).value.raw74) }
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_289(rest, child, &raw mut (*out).value.raw75) }
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_290(rest, child, &raw mut (*out).value.raw76) }
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_291(rest, child, &raw mut (*out).value.raw77) }
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_292(rest, child, &raw mut (*out).value.raw78) }
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_293(rest, child, &raw mut (*out).value.raw79) }
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_294(rest, child, &raw mut (*out).value.raw80) }
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_295(rest, child, &raw mut (*out).value.raw81) }
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_296(rest, child, &raw mut (*out).value.raw82) }
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_297(rest, child, &raw mut (*out).value.raw83) }
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_298(rest, child, &raw mut (*out).value.raw84) }
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_299(rest, child, &raw mut (*out).value.raw85) }
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_300(rest, child, &raw mut (*out).value.raw86) }
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_301(rest, child, &raw mut (*out).value.raw87) }
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_302(rest, child, &raw mut (*out).value.raw88) }
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_303(rest, child, &raw mut (*out).value.raw89) }
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_304(rest, child, &raw mut (*out).value.raw90) }
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_305(rest, child, &raw mut (*out).value.raw91) }
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_306(rest, child, &raw mut (*out).value.raw92) }
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_307(rest, child, &raw mut (*out).value.raw93) }
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_308(rest, child, &raw mut (*out).value.raw94) }
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_309(rest, child, &raw mut (*out).value.raw95) }
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_310(rest, child, &raw mut (*out).value.raw96) }
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_311(rest, child, &raw mut (*out).value.raw97) }
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_312(rest, child, &raw mut (*out).value.raw98) }
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_313(rest, child, &raw mut (*out).value.raw99) }
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_314(rest, child, &raw mut (*out).value.raw100) }
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_315(rest, child, &raw mut (*out).value.raw101) }
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_316(rest, child, &raw mut (*out).value.raw102) }
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_317(rest, child, &raw mut (*out).value.raw103) }
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_318(rest, child, &raw mut (*out).value.raw104) }
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_319(rest, child, &raw mut (*out).value.raw105) }
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_320(rest, child, &raw mut (*out).value.raw106) }
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_321(rest, child, &raw mut (*out).value.raw107) }
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_322(rest, child, &raw mut (*out).value.raw108) }
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_323(rest, child, &raw mut (*out).value.raw109) }
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_324(rest, child, &raw mut (*out).value.raw110) }
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_325(rest, child, &raw mut (*out).value.raw111) }
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_326(rest, child, &raw mut (*out).value.raw112) }
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_327(rest, child, &raw mut (*out).value.raw113) }
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_328(rest, child, &raw mut (*out).value.raw114) }
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_329(rest, child, &raw mut (*out).value.raw115) }
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_330(rest, child, &raw mut (*out).value.raw116) }
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_331(rest, child, &raw mut (*out).value.raw117) }
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_332(rest, child, &raw mut (*out).value.raw118) }
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_333(rest, child, &raw mut (*out).value.raw119) }
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_334(rest, child, &raw mut (*out).value.raw120) }
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_335(rest, child, &raw mut (*out).value.raw121) }
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_336(rest, child, &raw mut (*out).value.raw122) }
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_337(rest, child, &raw mut (*out).value.raw123) }
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_338(rest, child, &raw mut (*out).value.raw124) }
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_339(rest, child, &raw mut (*out).value.raw125) }
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_340(rest, child, &raw mut (*out).value.raw126) }
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_341(rest, child, &raw mut (*out).value.raw127) }
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_342(rest, child, &raw mut (*out).value.raw128) }
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value.blake_two256) }
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value.sha256) }
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value.keccak256) }
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_1(rest, child, &raw mut (*out).value.sha_three256) }
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_343(cur, child, &raw mut (*out).value.timelock_encrypted.encrypted)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.timelock_encrypted.reveal_round)
            }?;
            Ok(cur)
        }
        135 => {
            let _ = depth;
            Ok(rest)
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_344(rest, child, &raw mut (*out).value.big_raw) }
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_343(cur, child, &raw mut (*out).value.timelock_reveal_failed.encrypted)
            }?;
            cur = unsafe {
                decode_type_7(cur, child, &raw mut (*out).value.timelock_reveal_failed.reveal_round)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_221<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 1],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<1>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_222<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 2],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<2>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_223<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 3],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<3>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_224<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 5],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<5>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_225<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 6],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<6>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_226<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 7],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<7>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_227<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 9],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<9>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_228<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 10],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<10>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_229<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 11],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<11>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_230<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 12],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<12>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_231<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 13],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<13>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_232<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 14],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<14>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_233<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 15],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<15>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_234<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 16],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<16>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_235<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 17],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<17>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_236<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 18],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<18>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_237<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 19],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<19>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_238<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 21],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<21>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_239<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 22],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<22>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_240<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 23],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<23>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_241<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 24],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<24>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_242<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 25],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<25>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_243<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 26],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<26>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_244<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 27],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<27>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_245<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 28],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<28>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_246<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 29],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<29>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_247<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 30],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<30>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_248<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 31],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<31>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_249<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 33],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<33>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_250<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 34],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<34>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_251<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 35],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<35>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_252<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 36],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<36>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_253<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 37],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<37>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_254<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 38],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<38>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_255<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 39],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<39>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_256<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 40],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<40>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_257<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 41],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<41>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_258<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 42],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<42>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_259<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 43],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<43>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_260<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 44],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<44>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_261<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 45],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<45>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_262<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 46],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<46>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_263<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 47],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<47>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_264<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 48],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<48>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_265<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 49],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<49>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_266<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 50],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<50>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_267<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 51],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<51>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_268<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 52],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<52>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_269<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 53],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<53>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_270<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 54],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<54>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_271<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 55],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<55>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_272<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 56],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<56>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_273<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 57],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<57>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_274<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 58],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<58>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_275<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 59],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<59>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_276<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 60],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<60>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_277<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 61],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<61>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_278<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 62],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<62>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_279<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 63],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<63>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_280<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 66],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<66>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_281<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 67],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<67>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_282<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 68],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<68>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_283<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 69],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<69>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_284<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 70],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<70>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_285<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 71],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<71>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_286<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 72],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<72>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_287<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 73],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<73>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_288<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 74],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<74>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_289<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 75],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<75>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_290<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 76],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<76>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_291<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 77],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<77>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_292<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 78],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<78>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_293<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 79],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<79>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_294<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 80],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<80>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_295<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 81],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<81>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_296<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 82],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<82>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_297<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 83],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<83>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_298<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 84],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<84>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_299<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 85],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<85>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_300<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 86],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<86>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_301<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 87],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<87>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_302<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 88],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<88>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_303<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 89],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<89>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_304<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 90],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<90>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_305<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 91],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<91>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_306<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 92],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<92>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_307<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 93],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<93>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_308<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 94],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<94>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_309<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 95],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<95>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_310<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 96],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<96>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_311<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 97],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<97>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_312<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 98],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<98>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_313<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 99],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<99>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_314<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 100],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<100>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_315<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 101],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<101>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_316<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 102],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<102>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_317<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 103],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<103>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_318<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 104],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<104>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_319<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 105],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<105>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_320<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 106],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<106>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_321<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 107],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<107>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_322<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 108],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<108>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_323<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 109],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<109>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_324<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 110],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<110>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_325<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 111],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<111>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_326<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 112],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<112>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_327<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 113],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<113>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_328<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 114],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<114>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_329<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 115],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<115>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_330<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 116],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<116>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_331<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 117],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<117>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_332<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 118],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<118>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_333<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 119],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<119>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_334<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 120],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<120>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_335<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 121],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<121>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_336<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 122],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<122>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_337<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 123],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<123>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_338<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 124],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<124>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_339<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 125],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<125>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_340<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 126],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<126>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_341<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 127],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<127>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_342<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 128],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<128>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_343<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_344<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_345<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDataCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_219(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530023u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_349<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSpConsensusGrandpaPublicU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_350(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530039u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_350<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSpConsensusGrandpaPublicU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_351(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_351<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSpConsensusGrandpaPublic,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_352<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqAuthorityIdCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_353(input, child, out) }
}

pub unsafe fn decode_type_353<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqAuthorityIdCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_36(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353000Cu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_354<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRecycleOrBurnEnum,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_355<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFixedI128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_356(rest, child, &raw mut (*out).bits) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_356<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::scale::I128,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<16>(input)?;
    unsafe { (&raw mut (*out).bytes).write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_358<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFixedI128,
) -> Result<&'a [u8], DecodeError> {
    unsafe { decode_type_355(input, depth, out) }
}

pub unsafe fn decode_type_367<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFixedPointFixedU128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_370<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionV3View,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_371(rest, child, &raw mut (*out).value.legacy) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_375(rest, child, &raw mut (*out).value.eip2930) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_379(rest, child, &raw mut (*out).value.eip1559) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_380(rest, child, &raw mut (*out).value.eip7702) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_371<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLegacyTransaction,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).nonce) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_price) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_limit) }?;
    rest = unsafe { decode_type_372(rest, child, &raw mut (*out).action) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).value) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).input) }?;
    rest = unsafe { decode_type_373(rest, child, &raw mut (*out).signature) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_372<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionAction,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value.call) }
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_373<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLegacyTransactionSignature,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_374(rest, child, &raw mut (*out).v) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).r) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).s) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_374<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionRecoveryId,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_375<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEip2930TransactionView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).chain_id) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).nonce) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_price) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_limit) }?;
    rest = unsafe { decode_type_372(rest, child, &raw mut (*out).action) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).value) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).input) }?;
    rest = unsafe { decode_type_376(rest, child, &raw mut (*out).access_list) }?;
    rest = unsafe { decode_type_378(rest, child, &raw mut (*out).signature) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_376<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccessListItemViewCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_377(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530027u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_377<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccessListItemView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).address) }?;
    rest = unsafe { decode_type_52(rest, child, &raw mut (*out).storage_keys) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_378<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEip2930TransactionSignature,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).odd_y_parity) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).r) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).s) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_379<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEip1559TransactionView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).chain_id) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).nonce) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).max_priority_fee_per_gas) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).max_fee_per_gas) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_limit) }?;
    rest = unsafe { decode_type_372(rest, child, &raw mut (*out).action) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).value) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).input) }?;
    rest = unsafe { decode_type_376(rest, child, &raw mut (*out).access_list) }?;
    rest = unsafe { decode_type_378(rest, child, &raw mut (*out).signature) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_380<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEip7702TransactionView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).chain_id) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).nonce) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).max_priority_fee_per_gas) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).max_fee_per_gas) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_limit) }?;
    rest = unsafe { decode_type_372(rest, child, &raw mut (*out).destination) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).value) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).data) }?;
    rest = unsafe { decode_type_376(rest, child, &raw mut (*out).access_list) }?;
    rest = unsafe { decode_type_381(rest, child, &raw mut (*out).authorization_list) }?;
    rest = unsafe { decode_type_378(rest, child, &raw mut (*out).signature) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_381<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAuthorizationListItemCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_382(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530028u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_382<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAuthorizationListItem,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).chain_id) }?;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).address) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).nonce) }?;
    rest = unsafe { decode_type_383(rest, child, &raw mut (*out).signature) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_383<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMalleableTransactionSignature,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).odd_y_parity) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).r) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).s) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_388<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorH160Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_55(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353002Eu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_394<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPulse,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).round) }?;
    rest = unsafe { decode_type_395(rest, child, &raw mut (*out).randomness) }?;
    rest = unsafe { decode_type_396(rest, child, &raw mut (*out).signature) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_395<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_396<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_400<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_403<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBeaconConfiguration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_404(rest, child, &raw mut (*out).public_key) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).period) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).genesis_time) }?;
    rest = unsafe { decode_type_395(rest, child, &raw mut (*out).hash) }?;
    rest = unsafe { decode_type_395(rest, child, &raw mut (*out).group_hash) }?;
    rest = unsafe { decode_type_395(rest, child, &raw mut (*out).scheme_id) }?;
    rest = unsafe { decode_type_405(rest, child, &raw mut (*out).metadata) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_404<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_405<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMetadata,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_395(rest, child, &raw mut (*out).beacon_id) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_412<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut i64,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth;
    let (bytes, rest) = support::take_chunk::<8>(input)?;
    unsafe { out.write_unaligned(i64::from_le_bytes(bytes)) };
    Ok(rest)
}

pub unsafe fn decode_type_414<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_182(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_415<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDeterminism,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_418<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_419<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_425<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerbill,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_436<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorHashedDescriptor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).version) }?;
    rest = unsafe { decode_type_134(rest, child, &raw mut (*out).scheme) }?;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).initial_commitment) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_437<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMldsaDescriptor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).version) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).algorithm) }?;
    rest = unsafe { decode_type_171(rest, child, &raw mut (*out).initial_commitment) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_438<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDerivedDescriptorView,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.multisig.threshold) }?;
            cur =
                unsafe { decode_type_439(cur, child, &raw mut (*out).value.multisig.signatories) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.derivative.parent) }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.derivative.index) }?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_0(cur, child, &raw mut (*out).value.pure_proxy.spawner) }?;
            cur = unsafe {
                decode_type_395(cur, child, &raw mut (*out).value.pure_proxy.proxy_type)
            }?;
            cur = unsafe { decode_type_43(cur, child, &raw mut (*out).value.pure_proxy.index) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.pure_proxy.height) }?;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.pure_proxy.extrinsic_index)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_439<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_183(input, child, out) }
}

pub unsafe fn decode_type_447<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSpRuntimeHeaderView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).parent_hash) }?;
    rest = unsafe { decode_type_143(rest, child, &raw mut (*out).number) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).state_root) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).extrinsics_root) }?;
    rest = unsafe { decode_type_16(rest, child, &raw mut (*out).digest) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_448<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsic,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_469(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_469<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSpRuntimeUncheckedExtrinsic,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_470<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsicCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_448(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530033u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_471<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorH256Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_52(input, child, out) }
}

pub unsafe fn decode_type_472<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSlotPqAuthorityIdCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_99(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_352(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_473<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStoredState,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.pending_pause.scheduled_at)
            }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.pending_pause.delay) }?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_4(cur, child, &raw mut (*out).value.pending_resume.scheduled_at)
            }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.pending_resume.delay) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_474<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStoredPendingChange,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).scheduled_at) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).delay) }?;
    rest = unsafe { decode_type_475(rest, child, &raw mut (*out).next_authorities) }?;
    rest = unsafe { decode_type_57(rest, child, &raw mut (*out).forced) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_475<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTuplePqAuthorityIdU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_34(input, child, out) }
}

pub unsafe fn decode_type_476<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGrandpaError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_477<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalanceLockCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_480(input, child, out) }
}

pub unsafe fn decode_type_478<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalanceLock,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).id) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).amount) }?;
    rest = unsafe { decode_type_479(rest, child, &raw mut (*out).reasons) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_479<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReasons,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_480<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalanceLockCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_478(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353000Du32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_481<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReserveDataCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_483(input, child, out) }
}

pub unsafe fn decode_type_482<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReserveData,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).id) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).amount) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_483<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReserveDataCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_482(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353000Eu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_484<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorIdAmountRuntimeHoldReasonCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_490(input, child, out) }
}

pub unsafe fn decode_type_485<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorIdAmountRuntimeHoldReason,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_486(rest, child, &raw mut (*out).id) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).amount) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_486<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRuntimeHoldReason,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_487(rest, child, &raw mut (*out).value.preimage) }
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_488(rest, child, &raw mut (*out).value.safe_mode) }
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_489(rest, child, &raw mut (*out).value.contracts) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_487<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPreimageHoldReason,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_488<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSafeModeHoldReason,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_489<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractsHoldReason,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_490<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorIdAmountRuntimeHoldReasonCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_485(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353000Fu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_491<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorIdAmountRuntimeFreezeReasonCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_494(input, child, out) }
}

pub unsafe fn decode_type_492<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorIdAmountRuntimeFreezeReason,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_493(rest, child, &raw mut (*out).id) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).amount) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_493<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRuntimeFreezeReason,
) -> Result<&'a [u8], DecodeError> {
    let _ = (input, depth, out);
    Err(DecodeError::Malformed)
}

pub unsafe fn decode_type_494<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorIdAmountRuntimeFreezeReasonCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_492(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530010u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_495<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalancesError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_496<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReleases,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_497<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidAccountId32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_500<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleTupleU64AccountId32CursorU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_50(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_501<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDeferredBasketState,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).generation) }?;
    rest = unsafe { decode_type_358(rest, child, &raw mut (*out).rate) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).debt_count) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_502<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidDeferredBasketDebtCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_504(input, child, out) }
}

pub unsafe fn decode_type_503<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDeferredBasketDebt,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).generation) }?;
    rest = unsafe { decode_type_358(rest, child, &raw mut (*out).amount) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_504<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidDeferredBasketDebtCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_505(input, child, out) }
}

pub unsafe fn decode_type_505<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidDeferredBasketDebtCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_506(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530011u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_506<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidDeferredBasketDebt,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_503(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_508<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDeferredBasketConversion,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_358(rest, child, &raw mut (*out).shares_per_alpha) }?;
    rest = unsafe { decode_type_358(rest, child, &raw mut (*out).cash_per_alpha) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).debt_count) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_509<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubstrateFixedU128,
) -> Result<&'a [u8], DecodeError> {
    unsafe { decode_type_59(input, depth, out) }
}

pub unsafe fn decode_type_510<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU32H256,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_511<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSafeFloat,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).mantissa) }?;
    rest = unsafe { decode_type_412(rest, child, &raw mut (*out).exponent) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_514<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLockState,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).locked_mass) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).conviction) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).last_update) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_516<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBytes,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_15(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_517<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64FixedI128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_358(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_518<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64SubstrateFixedU128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_519<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64TupleSubstrateFixedU128SubstrateFixedU128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_520(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_520<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSubstrateFixedU128SubstrateFixedU128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_521<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorUnmatured,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_520(rest, child, &raw mut (*out).last) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).withheld) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).covers) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).new_covers) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_522<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_74(input, child, out) }
}

pub unsafe fn decode_type_525<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetLifecycleState,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_526<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U16,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_527<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDissolveCleanupStatus,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_528(rest, child, &raw mut (*out).phase) }?;
    rest = unsafe { decode_type_516(rest, child, &raw mut (*out).last_key) }?;
    rest = unsafe { decode_type_529(rest, child, &raw mut (*out).subnet_total_alpha_value) }?;
    rest = unsafe { decode_type_529(rest, child, &raw mut (*out).subnet_distributed_tao) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_528<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDissolveCleanupPhase,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_529<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU128,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_9(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_530<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNetworkRegistrationInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_531(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530014u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_531<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNetworkRegistrationInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).coldkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).mechid) }?;
    rest = unsafe { decode_type_70(rest, child, &raw mut (*out).identity) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).lock_amount) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).median_subnet_alpha_price) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).registration_block) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).lock_id) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_532<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_534<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U64U64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_535(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530016u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_535<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U64U64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_536<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBoolCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_10(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530017u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_537<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerU16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_47(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530018u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_539<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_526(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530019u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_540<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAxonInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).block) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).version) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).ip) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).port) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).ip_type) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).protocol) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).placeholder1) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).placeholder2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_541<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNeuronCertificate,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_542(rest, child, &raw mut (*out).public_key) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).algorithm) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_542<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_543<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPrometheusInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).block) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).version) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).ip) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).port) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).ip_type) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_544<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorServiceInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_77(rest, child, &raw mut (*out).url) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_545<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorChainIdentityV2,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).name) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).url) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).github_repo) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).image) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).discord) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).description) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).additional) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_547<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64TaoBalanceAlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_549<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH256U64U64U64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_550(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353001Au32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_550<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH256U64U64U64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_2) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_3) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_552<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U64BytesU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_553(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353001Bu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_553<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U64BytesU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_192(rest, child, &raw mut (*out).field_2) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_3) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_554<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32BytesU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_555(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353001Cu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_555<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32BytesU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_192(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_556<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64U64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_557<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64U32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_558<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64U32OptRootClaimHotkeyWork,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_559(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_559<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptRootClaimHotkeyWork,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_560(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_560<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRootClaimHotkeyWork,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rows) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).queued) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).new_rows) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_561<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidFixedI128Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_562(input, child, out) }
}

pub unsafe fn decode_type_562<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidFixedI128Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_563(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353001Du32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_563<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidFixedI128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_355(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_564<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaBaselineOf,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).price_divisor) }?;
    rest = unsafe { decode_type_355(rest, child, &raw mut (*out).rate0) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).tr_splice) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).first_block) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_565<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaIndexSnapshotOf,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).bag_level) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).stake_level) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).block) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_566<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaIndexSweepOf,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).cursor) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).weight_sum) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).rel_bag_sum) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).rel_stake_sum) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_567<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaIndexFundSampleOf,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).nav) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).display) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).stake) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_568<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH160U64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_570<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_572(input, child, out) }
}

pub unsafe fn decode_type_571<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_572<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU16U64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_571(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353001Eu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_573<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetLease,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).beneficiary) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).coldkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_196(rest, child, &raw mut (*out).emissions_share) }?;
    rest = unsafe { decode_type_57(rest, child, &raw mut (*out).end_block) }?;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).cost) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_575<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMinerCollateralState,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).locked) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).drain_ratio) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).min_locked) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).earned) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_576<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_183(input, child, out) }
}

pub unsafe fn decode_type_578<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU16,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_43(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_579<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPendingMechWeightDelegateMove,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).uid) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).destination) }?;
    rest = unsafe { decode_type_81(rest, child, &raw mut (*out).delegate) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_583<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGammaDeposit,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).coldkey) }?;
    rest = unsafe { decode_type_76(rest, child, &raw mut (*out).balance) }?;
    rest = unsafe { decode_type_584(rest, child, &raw mut (*out).daily_spend_cap) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_584<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptGammaDailySpendCap,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_585(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_585<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGammaDailySpendCap,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_76(rest, child, &raw mut (*out).cap) }?;
    rest = unsafe { decode_type_586(rest, child, &raw mut (*out).bucket) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_586<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleGammaBalanceU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_76(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_587<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_183(input, child, out) }
}

pub unsafe fn decode_type_588<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_78(input, child, out) }
}

pub unsafe fn decode_type_590<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTaoUsdPriceState,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).accepted) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).feed) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).fed_at) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_591<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPalletId,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_592<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 36
        | 37 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 48 | 49 | 50 | 51 | 52 | 53
        | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 | 64 | 65 | 66 | 67 | 68 | 69 | 70
        | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87
        | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 | 96 | 97 | 98 | 99 | 100 | 101 | 102 | 103
        | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117
        | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 | 128 | 129 | 130 | 131
        | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145
        | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159
        | 160 | 161 | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173
        | 174 | 175 | 176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187
        | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195 | 196 | 197 | 198 | 199 | 200 | 201
        | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212 | 213 | 214 | 215
        | 216 | 217 | 218 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_593<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorUtilityError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_594<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSudoError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_596<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMultisig,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_86(rest, child, &raw mut (*out).when) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).deposit) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).depositor) }?;
    rest = unsafe { decode_type_597(rest, child, &raw mut (*out).approvals) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_597<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_183(input, child, out) }
}

pub unsafe fn decode_type_598<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMultisigError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_599<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOldRequestStatus,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur =
                unsafe { decode_type_532(cur, child, &raw mut (*out).value.unrequested.deposit) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.unrequested.len) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_600(cur, child, &raw mut (*out).value.requested.deposit) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.requested.count) }?;
            cur = unsafe { decode_type_57(cur, child, &raw mut (*out).value.requested.len) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_600<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleAccountId32TaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_532(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_601<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRequestStatus,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_603(cur, child, &raw mut (*out).value.unrequested.ticket) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.unrequested.len) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_604(cur, child, &raw mut (*out).value.requested.maybe_ticket)
            }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.requested.count) }?;
            cur = unsafe { decode_type_57(cur, child, &raw mut (*out).value.requested.maybe_len) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_602<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorHoldConsideration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_603<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32HoldConsideration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_602(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_604<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleAccountId32HoldConsideration,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_603(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_606<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_607<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPreimageError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_608<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptScheduledCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_613(input, child, out) }
}

pub unsafe fn decode_type_609<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptScheduled,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_610(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_610<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorScheduled,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_90(rest, child, &raw mut (*out).maybe_id) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).priority) }?;
    rest = unsafe { decode_type_611(rest, child, &raw mut (*out).call) }?;
    rest = unsafe { decode_type_213(rest, child, &raw mut (*out).maybe_periodic) }?;
    rest = unsafe { decode_type_205(rest, child, &raw mut (*out).origin) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_611<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBounded,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_14(rest, child, &raw mut (*out).value.legacy) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_612(rest, child, &raw mut (*out).value.inline_) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe { decode_type_14(cur, child, &raw mut (*out).value.lookup.hash) }?;
            cur = unsafe { decode_type_4(cur, child, &raw mut (*out).value.lookup.len) }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_612<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_613<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptScheduledCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_609(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353001Fu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_614<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRetryConfig,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).total_retries) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).remaining) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).period) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_615<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSchedulerError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_616<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleProxyDefinitionCursorTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_617(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_617<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyDefinitionCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_619(input, child, out) }
}

pub unsafe fn decode_type_618<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyDefinition,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).delegate) }?;
    rest = unsafe { decode_type_92(rest, child, &raw mut (*out).proxy_type) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).delay) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_619<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyDefinitionCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_618(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530020u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_620<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAnnouncementCursorTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_621(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_621<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAnnouncementCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_623(input, child, out) }
}

pub unsafe fn decode_type_622<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAnnouncement,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).real) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).call_hash) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).height) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_623<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAnnouncementCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_622(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530021u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_624<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorProxyError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_625<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_626(input, child, out) }
}

pub unsafe fn decode_type_626<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_497(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530022u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_631<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRegistration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).deposit) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).block) }?;
    rest = unsafe { decode_type_217(rest, child, &raw mut (*out).info) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_632<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytesU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_633(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530024u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_633<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytesU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_634<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorUsageTracker,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).last_epoch) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).used_space) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_636<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCommitBurnParameters,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).enabled) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).min_burn) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).max_burn) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).half_life) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).increase_mult) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).last_update_block) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_637<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCommitmentsError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_638<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqAuthorityRegistrationCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_640(input, child, out) }
}

pub unsafe fn decode_type_639<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqAuthorityRegistration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).account) }?;
    rest = unsafe { decode_type_36(rest, child, &raw mut (*out).aura) }?;
    rest = unsafe { decode_type_36(rest, child, &raw mut (*out).grandpa) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_640<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqAuthorityRegistrationCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_639(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530025u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_641<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleOptSlotOptU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_642(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_642<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSlot,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_99(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_643<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSlotTuplePqAuthorityIdAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_99(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_644(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_644<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTuplePqAuthorityIdAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_646(input, child, out) }
}

pub unsafe fn decode_type_645<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTuplePqAuthorityIdAccountId32,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_36(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_646<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTuplePqAuthorityIdAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_645(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530026u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_647<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU32TuplePqAuthorityIdU64CursorBool,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_34(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_648<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAdminUtilsError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_650<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSafeModeError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_651<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleTransactionV3ViewTransactionStatusReceiptV4,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_370(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_652(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_657(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_652<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionStatus,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).transaction_hash) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).transaction_index) }?;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).from) }?;
    rest = unsafe { decode_type_653(rest, child, &raw mut (*out).to) }?;
    rest = unsafe { decode_type_653(rest, child, &raw mut (*out).contract_address) }?;
    rest = unsafe { decode_type_654(rest, child, &raw mut (*out).logs) }?;
    rest = unsafe { decode_type_655(rest, child, &raw mut (*out).logs_bloom) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_653<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptH160,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_55(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_654<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLogCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_112(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530029u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_655<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBloom,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_656(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_656<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u8; 256],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    let (bytes, rest) = support::take_chunk::<256>(input)?;
    unsafe { out.write_unaligned(bytes) };
    Ok(rest)
}

pub unsafe fn decode_type_657<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReceiptV4,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_658(rest, child, &raw mut (*out).value.legacy) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_658(rest, child, &raw mut (*out).value.eip2930) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_658(rest, child, &raw mut (*out).value.eip1559) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_658(rest, child, &raw mut (*out).value.eip7702) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_658<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEip658ReceiptData,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).status_code) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).used_gas) }?;
    rest = unsafe { decode_type_655(rest, child, &raw mut (*out).logs_bloom) }?;
    rest = unsafe { decode_type_654(rest, child, &raw mut (*out).logs) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_659<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEthereumBlock,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_660(rest, child, &raw mut (*out).header) }?;
    rest = unsafe { decode_type_662(rest, child, &raw mut (*out).transactions) }?;
    rest = unsafe { decode_type_663(rest, child, &raw mut (*out).ommers) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_660<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEthereumHeader,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).parent_hash) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).ommers_hash) }?;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).beneficiary) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).state_root) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).transactions_root) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).receipts_root) }?;
    rest = unsafe { decode_type_655(rest, child, &raw mut (*out).logs_bloom) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).number) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_limit) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).gas_used) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).timestamp) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).extra_data) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).mix_hash) }?;
    rest = unsafe { decode_type_661(rest, child, &raw mut (*out).nonce) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_661<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorH64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_662<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionV3ViewCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_370(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353002Au32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_663<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEthereumHeaderCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_660(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353002Bu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_664<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReceiptV4Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_657(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353002Cu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_665<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionStatusCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_652(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353002Du32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_666<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEthereumError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_667<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCodeMetadata,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).size) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).hash) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_669<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEvmError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_670<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDrandError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_671<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCrowdloanInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).creator) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).deposit) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).min_contribution) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).end) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).cap) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).funds_account) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).raised) }?;
    rest = unsafe { decode_type_81(rest, child, &raw mut (*out).target_address) }?;
    rest = unsafe { decode_type_672(rest, child, &raw mut (*out).call) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).finalized) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).contributors_count) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_672<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBounded,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_611(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_673<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCrowdloanError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_674<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBalancer,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_675(rest, child, &raw mut (*out).quote) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_675<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerquintill,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_676<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNonZeroU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_677<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubtensorSwapError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_678<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::slice::Slice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_15(input, child, out) }
}

pub unsafe fn decode_type_679<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCodeInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).deposit) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).refcount) }?;
    rest = unsafe { decode_type_415(rest, child, &raw mut (*out).determinism) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).code_len) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_680<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_612(rest, child, &raw mut (*out).trie_id) }?;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).code_hash) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).storage_bytes) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).storage_items) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).storage_byte_deposit) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).storage_item_deposit) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).storage_base_deposit) }?;
    rest = unsafe { decode_type_681(rest, child, &raw mut (*out).delegate_dependencies) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_681<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH256TaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_682(input, child, out) }
}

pub unsafe fn decode_type_682<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH256TaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_683(input, child, out) }
}

pub unsafe fn decode_type_683<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH256TaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_684(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353002Fu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_684<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleH256TaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_685<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDeletionQueueManager,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).insert_counter) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).delete_counter) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_686<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSchedule,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_687(rest, child, &raw mut (*out).limits) }?;
    rest = unsafe { decode_type_688(rest, child, &raw mut (*out).instruction_weights) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_687<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLimits,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).event_topics) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).memory_pages) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).subject_len) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).payload_len) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).runtime_memory) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).validator_runtime_memory) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).event_ref_time) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_688<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorInstructionWeights,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).base) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_689<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut (),
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = out;
    Ok(input)
}

pub unsafe fn decode_type_696<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorApiVersion,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_697<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractsError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 36 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_698<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPendingExtrinsic,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).who) }?;
    rest = unsafe { decode_type_419(rest, child, &raw mut (*out).encrypted_call) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).submitted_at) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_699<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorShieldError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_700<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOrderStatus,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_7(rest, child, &raw mut (*out).value.partially_filled) }
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_701<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountOrderApprovals,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).highest_nonce) }?;
    rest = unsafe { decode_type_702(rest, child, &raw mut (*out).orders) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_702<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64OrderApprovalCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_705(input, child, out) }
}

pub unsafe fn decode_type_703<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOrderApproval,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).id) }?;
    rest = unsafe { decode_type_171(rest, child, &raw mut (*out).commitment) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).expiry) }?;
    rest = unsafe { decode_type_704(rest, child, &raw mut (*out).status) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_704<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptOrderStatus,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_700(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_705<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64OrderApprovalCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_706(input, child, out) }
}

pub unsafe fn decode_type_706<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64OrderApprovalCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_707(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530030u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_707<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU64OrderApproval,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_703(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_708<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLinkedOutput,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).signer) }?;
    rest = unsafe { decode_type_128(rest, child, &raw mut (*out).asset) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).total) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).expires_at) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_709<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLimitOrdersError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_710<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccountRecord,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_436(rest, child, &raw mut (*out).descriptor) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).generation) }?;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).commitment) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_711<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMlDsaAccountRecord,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_437(rest, child, &raw mut (*out).descriptor) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).generation) }?;
    rest = unsafe { decode_type_171(rest, child, &raw mut (*out).commitment) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_712<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDerivedAuthorityRecord,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_438(rest, child, &raw mut (*out).descriptor) }?;
    rest = unsafe { decode_type_439(rest, child, &raw mut (*out).pq_dependencies) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).depth) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).nodes) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_713<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleU8OptAccountId32Bool,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_81(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_714<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorHashedAccountsError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_715<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBoundPqKey,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_131(rest, child, &raw mut (*out).scheme) }?;
    rest = unsafe { decode_type_400(rest, child, &raw mut (*out).public_) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_716<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorH160IndexProgress,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_653(rest, child, &raw mut (*out).value.revealed) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_653(rest, child, &raw mut (*out).value.rotating) }
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_717<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPqKeysError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_718<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPosition,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).q) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).proceeds) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).collateral) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).opened_at) }?;
    rest = unsafe { decode_type_719(rest, child, &raw mut (*out).accrual) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).charge_by) }?;
    rest = unsafe { decode_type_139(rest, child, &raw mut (*out).kind) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_tao) }?;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).interest_base) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_719<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAccrual,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_720(rest, child, &raw mut (*out).seen) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).remainder) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).due) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_720<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDebtSums,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).base) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).stretched) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).capped) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_721<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorShortRootLock,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).locked) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_722<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongPosition,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).collateral) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).opened_at) }?;
    rest = unsafe { decode_type_723(rest, child, &raw mut (*out).accrual) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).charge_by) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_723<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongAccrual,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_724(rest, child, &raw mut (*out).seen) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).remainder) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_724<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRateSums,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).base) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).cap) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_725<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32LockState,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_514(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_726<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSideNetUidCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_729(input, child, out) }
}

pub unsafe fn decode_type_727<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSideNetUid,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_728(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_728<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSide,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_729<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSideNetUidCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_727(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530031u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_730<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDebtIndex,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_720(rest, child, &raw mut (*out).sums) }?;
    rest = unsafe { decode_type_724(rest, child, &raw mut (*out).rates) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).at) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_731<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBlockStartPool,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).at) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).alpha) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).spot) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_736<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8Bytes8,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_737<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLendingError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_738<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExtrinsicInclusionMode,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_739<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOpaqueMetadata,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_740<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptOpaqueMetadata,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_739(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_741<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_4(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530032u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_742<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultResultUnitDispatchErrorTransactionValidityError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_48(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_743(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_743<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTransactionValidityError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_744(rest, child, &raw mut (*out).value.invalid) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_745(rest, child, &raw mut (*out).value.unknown) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_744<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorInvalidTransaction,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        4 => {
            let _ = depth;
            Ok(rest)
        }
        5 => {
            let _ = depth;
            Ok(rest)
        }
        6 => {
            let _ = depth;
            Ok(rest)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_2(rest, child, &raw mut (*out).value.custom) }
        }
        8 => {
            let _ = depth;
            Ok(rest)
        }
        9 => {
            let _ = depth;
            Ok(rest)
        }
        10 => {
            let _ = depth;
            Ok(rest)
        }
        11 => {
            let _ = depth;
            Ok(rest)
        }
        12 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_745<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorUnknownTransaction,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_2(rest, child, &raw mut (*out).value.custom) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_746<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorInherentDataView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_747(rest, child, &raw mut (*out).data) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_747<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8BytesCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_748(input, child, out) }
}

pub unsafe fn decode_type_748<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8BytesCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_749(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530034u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_749<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytes8Bytes,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_160(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_750<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCheckInherentsResult,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).okay) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).fatal_error) }?;
    rest = unsafe { decode_type_746(rest, child, &raw mut (*out).errors) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_751<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultUnitStr,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_108(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_753<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStrCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_108(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530035u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_755<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultValidTransactionTransactionValidityError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_756(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_743(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_756<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorValidTransaction,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).priority) }?;
    rest = unsafe { decode_type_148(rest, child, &raw mut (*out).requires_) }?;
    rest = unsafe { decode_type_148(rest, child, &raw mut (*out).provides) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).longevity) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).propagate) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_757<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSlotDuration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_758<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAppSr25519PublicCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_759(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530037u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_759<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAppSr25519Public,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_760<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleSlotBytesCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_761(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_761<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSlotBytesCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_99(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_148(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_762<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleBytesKeyTypeIdCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_763(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_763<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytesKeyTypeIdCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_764(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530038u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_764<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleBytesKeyTypeId,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_765(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_765<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorKeyTypeId,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_19(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_766<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOpaqueValue,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_767<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptUnit,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_768<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptOpaqueValue,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_766(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_769<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorRuntimeDispatchInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).weight) }?;
    rest = unsafe { decode_type_25(rest, child, &raw mut (*out).class_) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).partial_fee) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_770<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFeeDetails,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_771(rest, child, &raw mut (*out).inclusion_fee) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).tip) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_771<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptInclusionFee,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_772(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_772<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorInclusionFee,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).base_fee) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).len_fee) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).adjusted_weight_fee) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_773<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasic,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).balance) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).nonce) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_776<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultExecutionInfoV2BytesDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_777(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_777<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExecutionInfoV2Bytes,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_103(rest, child, &raw mut (*out).exit_reason) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).value) }?;
    rest = unsafe { decode_type_778(rest, child, &raw mut (*out).used_gas) }?;
    rest = unsafe { decode_type_779(rest, child, &raw mut (*out).weight_info) }?;
    rest = unsafe { decode_type_654(rest, child, &raw mut (*out).logs) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_778<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorUsedGas,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).standard) }?;
    rest = unsafe { decode_type_114(rest, child, &raw mut (*out).effective) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_779<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptWeightInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_780(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_780<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorWeightInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).ref_time_limit) }?;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).proof_size_limit) }?;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).ref_time_usage) }?;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).proof_size_usage) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_781<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultExecutionInfoV2H160DispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_782(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_782<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExecutionInfoV2H160,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_103(rest, child, &raw mut (*out).exit_reason) }?;
    rest = unsafe { decode_type_55(rest, child, &raw mut (*out).value) }?;
    rest = unsafe { decode_type_778(rest, child, &raw mut (*out).used_gas) }?;
    rest = unsafe { decode_type_779(rest, child, &raw mut (*out).weight_info) }?;
    rest = unsafe { decode_type_654(rest, child, &raw mut (*out).logs) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_783<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptEthereumBlock,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_659(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_784<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptReceiptV4Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_664(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_785<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTransactionStatusCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_665(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_786<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleOptEthereumBlockOptReceiptV4CursorOptTransactionStatusCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_783(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_784(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_785(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_787<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptPermill,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_116(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_788<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleOptEthereumBlockOptTransactionStatusCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_783(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_785(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_789<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractResultExecReturnValueDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).gas_consumed) }?;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).gas_required) }?;
    rest = unsafe { decode_type_793(rest, child, &raw mut (*out).storage_deposit) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).debug_message) }?;
    rest = unsafe { decode_type_790(rest, child, &raw mut (*out).result) }?;
    rest = unsafe { decode_type_794(rest, child, &raw mut (*out).events) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_790<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultExecReturnValueDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_791(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_791<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorExecReturnValue,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_792(rest, child, &raw mut (*out).flags) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).data) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_792<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorReturnFlags,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).bits) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_793<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStorageDeposit,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_6(rest, child, &raw mut (*out).value.refund) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_6(rest, child, &raw mut (*out).value.charge) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_794<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptEventRecordCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_795(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_795<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEventRecordCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_21(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530009u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_797<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractResultInstantiateReturnValueDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).gas_consumed) }?;
    rest = unsafe { decode_type_12(rest, child, &raw mut (*out).gas_required) }?;
    rest = unsafe { decode_type_793(rest, child, &raw mut (*out).storage_deposit) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).debug_message) }?;
    rest = unsafe { decode_type_798(rest, child, &raw mut (*out).result) }?;
    rest = unsafe { decode_type_794(rest, child, &raw mut (*out).events) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_798<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultInstantiateReturnValueDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_799(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_799<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorInstantiateReturnValue,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_791(rest, child, &raw mut (*out).result) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).account_id) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_800<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultCodeUploadReturnValueDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_801(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_801<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCodeUploadReturnValue,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_14(rest, child, &raw mut (*out).code_hash) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).deposit) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_802<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultOptBytesContractAccessError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_516(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_803(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_803<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorContractAccessError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_804<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDelegateInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_805(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353003Cu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_805<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDelegateInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).delegate_ss58) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).take) }?;
    rest = unsafe { decode_type_807(rest, child, &raw mut (*out).nominators) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner_ss58) }?;
    rest = unsafe { decode_type_53(rest, child, &raw mut (*out).registrations) }?;
    rest = unsafe { decode_type_53(rest, child, &raw mut (*out).validator_permits) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).return_per_1000) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).total_daily_return) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_806<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerU16,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u16, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out).value).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_807<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TupleNetUidU64CursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_808(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353003Bu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_808<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TupleNetUidU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_809(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_809<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_810(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353003Au32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_810<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_811<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptDelegateInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_805(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_812<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleDelegateInfoTupleNetUidAlphaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_813(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353003Du32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_813<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleDelegateInfoTupleNetUidAlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_805(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_814(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_814<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidAlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_815<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u64, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out).value).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_816<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNeuronInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_817(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530040u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_817<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNeuronInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).coldkey) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).uid) }?;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).active) }?;
    rest = unsafe { decode_type_540(rest, child, &raw mut (*out).axon_info) }?;
    rest = unsafe { decode_type_543(rest, child, &raw mut (*out).prometheus_info) }?;
    rest = unsafe { decode_type_818(rest, child, &raw mut (*out).stake) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rank) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).incentive) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).consensus) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).trust) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).validator_trust) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).dividends) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).last_update) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).validator_permit) }?;
    rest = unsafe { decode_type_188(rest, child, &raw mut (*out).weights) }?;
    rest = unsafe { decode_type_188(rest, child, &raw mut (*out).bonds) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).pruning_score) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_818<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32AlphaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_819(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353003Eu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_819<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32AlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_820<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptNeuronInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_817(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_821<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNeuronInfoLiteCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_822(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530041u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_822<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorNeuronInfoLite,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).coldkey) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).uid) }?;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).active) }?;
    rest = unsafe { decode_type_540(rest, child, &raw mut (*out).axon_info) }?;
    rest = unsafe { decode_type_543(rest, child, &raw mut (*out).prometheus_info) }?;
    rest = unsafe { decode_type_818(rest, child, &raw mut (*out).stake) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rank) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).incentive) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).consensus) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).trust) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).validator_trust) }?;
    rest = unsafe { decode_type_806(rest, child, &raw mut (*out).dividends) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).last_update) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).validator_permit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).pruning_score) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_823<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptNeuronInfoLite,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_822(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_824<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_825(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_825<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rho) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).kappa) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).immunity_period) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_allowed_validators) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).min_allowed_weights) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_weights_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).scaling_law_power) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).subnetwork_n) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_allowed_uids) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).blocks_since_last_step) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).network_modality) }?;
    rest = unsafe { decode_type_826(rest, child, &raw mut (*out).network_connect) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).emission_values) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_826<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU16Array2Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_827(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530042u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_827<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut [u16; 2],
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    let base = out.cast::<u16>();
    for index in 0..2usize {
        rest = unsafe { decode_type_43(rest, child, base.add(index)) }?;
    }
    Ok(rest)
}

pub unsafe fn decode_type_828<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_824(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530043u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_829<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetInfov2,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_830(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_830<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetInfov2,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rho) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).kappa) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).immunity_period) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_allowed_validators) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).min_allowed_weights) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_weights_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).scaling_law_power) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).subnetwork_n) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_allowed_uids) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).blocks_since_last_step) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).network_modality) }?;
    rest = unsafe { decode_type_826(rest, child, &raw mut (*out).network_connect) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).emission_value) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner) }?;
    rest = unsafe { decode_type_70(rest, child, &raw mut (*out).identity) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_831<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetInfov2Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_829(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530044u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_832<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetHyperparams,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_833(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_833<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetHyperparams,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rho) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).kappa) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).immunity_period) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).min_allowed_weights) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_weights_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).min_difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).max_difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).weights_version) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).weights_rate_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).adjustment_interval) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).activity_cutoff) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).registration_allowed) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).target_regs_per_interval) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).min_burn) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).max_burn) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).bonds_moving_avg) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_regs_per_block) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).serving_rate_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_validators) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).adjustment_alpha) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).commit_reveal_period) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).commit_reveal_weights_enabled) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).alpha_high) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).alpha_low) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).liquid_alpha_enabled) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_834<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetHyperparamsV2,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_835(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_835<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetHyperparamsV2,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rho) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).kappa) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).immunity_period) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).min_allowed_weights) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_weights_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).min_difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).max_difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).weights_version) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).weights_rate_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).adjustment_interval) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).activity_cutoff) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).registration_allowed) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).target_regs_per_interval) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).min_burn) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).max_burn) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).bonds_moving_avg) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_regs_per_block) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).serving_rate_limit) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_validators) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).adjustment_alpha) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).commit_reveal_period) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).commit_reveal_weights_enabled) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).alpha_high) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).alpha_low) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).liquid_alpha_enabled) }?;
    rest = unsafe { decode_type_836(rest, child, &raw mut (*out).alpha_sigmoid_steepness) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).yuma_version) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).subnet_is_active) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).transfers_enabled) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).bonds_reset_enabled) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).user_liquidity_enabled) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_836<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFixedI64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_412(rest, child, &raw mut (*out).bits) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_837<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptDynamicInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_838(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530046u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_838<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptDynamicInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_839(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_839<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorDynamicInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner_hotkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner_coldkey) }?;
    rest = unsafe { decode_type_840(rest, child, &raw mut (*out).subnet_name) }?;
    rest = unsafe { decode_type_840(rest, child, &raw mut (*out).token_symbol) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).last_step) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).blocks_since_last_step) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_in) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_out) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).tao_in) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_out_emission) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_in_emission) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).tao_in_emission) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).pending_alpha_emission) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).pending_root_emission) }?;
    rest = unsafe { decode_type_842(rest, child, &raw mut (*out).subnet_volume) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).network_registered_at) }?;
    rest = unsafe { decode_type_70(rest, child, &raw mut (*out).subnet_identity) }?;
    rest = unsafe { decode_type_355(rest, child, &raw mut (*out).moving_price) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_840<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU8Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_841(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530045u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_841<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut u8,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u8, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe { (&raw mut (*out)).write_unaligned(value) };
    Ok(rest)
}

pub unsafe fn decode_type_842<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut bittensor_c::scale::U128,
) -> Result<&'a [u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (value, rest): (u128, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    unsafe {
        (&raw mut (*out)).write_unaligned(bittensor_c::scale::U128 { bytes: value.to_le_bytes() })
    };
    Ok(rest)
}

pub unsafe fn decode_type_843<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptMetagraphCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_844(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353004Fu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_844<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptMetagraph,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_845(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_845<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMetagraph,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_840(rest, child, &raw mut (*out).name) }?;
    rest = unsafe { decode_type_840(rest, child, &raw mut (*out).symbol) }?;
    rest = unsafe { decode_type_70(rest, child, &raw mut (*out).identity) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).network_registered_at) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner_hotkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).owner_coldkey) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).block) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).last_step) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).blocks_since_last_step) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).subnet_emission) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_in) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_out) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).tao_in) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_out_emission) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).alpha_in_emission) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).tao_in_emission) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).pending_alpha_emission) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).pending_root_emission) }?;
    rest = unsafe { decode_type_842(rest, child, &raw mut (*out).subnet_volume) }?;
    rest = unsafe { decode_type_355(rest, child, &raw mut (*out).moving_price) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).rho) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).kappa) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).min_allowed_weights) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_weights_limit) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).weights_version) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).weights_rate_limit) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).activity_cutoff) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_validators) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).num_uids) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_uids) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).registration_allowed) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).pow_registration_allowed) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).immunity_period) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).min_difficulty) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).max_difficulty) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).min_burn) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).max_burn) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).adjustment_alpha) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).adjustment_interval) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).target_regs_per_interval) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).max_regs_per_block) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).serving_rate_limit) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).commit_reveal_weights_enabled) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).commit_reveal_period) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).liquid_alpha_enabled) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).alpha_high) }?;
    rest = unsafe { decode_type_190(rest, child, &raw mut (*out).alpha_low) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).bonds_moving_avg) }?;
    rest = unsafe { decode_type_183(rest, child, &raw mut (*out).hotkeys) }?;
    rest = unsafe { decode_type_183(rest, child, &raw mut (*out).coldkeys) }?;
    rest = unsafe { decode_type_846(rest, child, &raw mut (*out).identities) }?;
    rest = unsafe { decode_type_848(rest, child, &raw mut (*out).axons) }?;
    rest = unsafe { decode_type_536(rest, child, &raw mut (*out).active) }?;
    rest = unsafe { decode_type_536(rest, child, &raw mut (*out).validator_permit) }?;
    rest = unsafe { decode_type_849(rest, child, &raw mut (*out).pruning_score) }?;
    rest = unsafe { decode_type_191(rest, child, &raw mut (*out).last_update) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).dividends) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).incentives) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).consensus) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).trust) }?;
    rest = unsafe { decode_type_849(rest, child, &raw mut (*out).rank) }?;
    rest = unsafe { decode_type_191(rest, child, &raw mut (*out).block_at_registration) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).alpha_stake) }?;
    rest = unsafe { decode_type_852(rest, child, &raw mut (*out).tao_stake) }?;
    rest = unsafe { decode_type_852(rest, child, &raw mut (*out).total_stake) }?;
    rest = unsafe { decode_type_853(rest, child, &raw mut (*out).tao_dividends_per_hotkey) }?;
    rest = unsafe { decode_type_818(rest, child, &raw mut (*out).alpha_dividends_per_hotkey) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).collateral_locked) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).collateral_min) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).collateral_earned) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_846<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptChainIdentityV2Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_847(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530047u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_847<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptChainIdentityV2,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_545(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_848<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAxonInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_540(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530048u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_849<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorU16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_190(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530049u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_850<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAlphaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_815(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353004Bu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_851<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPerU16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_806(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353004Cu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_852<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_182(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353004Du32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_853<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_854(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353004Eu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_854<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_855<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetState,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_856(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_856<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetState,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_183(rest, child, &raw mut (*out).hotkeys) }?;
    rest = unsafe { decode_type_183(rest, child, &raw mut (*out).coldkeys) }?;
    rest = unsafe { decode_type_536(rest, child, &raw mut (*out).active) }?;
    rest = unsafe { decode_type_536(rest, child, &raw mut (*out).validator_permit) }?;
    rest = unsafe { decode_type_849(rest, child, &raw mut (*out).pruning_score) }?;
    rest = unsafe { decode_type_191(rest, child, &raw mut (*out).last_update) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).dividends) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).incentives) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).consensus) }?;
    rest = unsafe { decode_type_851(rest, child, &raw mut (*out).trust) }?;
    rest = unsafe { decode_type_849(rest, child, &raw mut (*out).rank) }?;
    rest = unsafe { decode_type_191(rest, child, &raw mut (*out).block_at_registration) }?;
    rest = unsafe { decode_type_850(rest, child, &raw mut (*out).alpha_stake) }?;
    rest = unsafe { decode_type_852(rest, child, &raw mut (*out).tao_stake) }?;
    rest = unsafe { decode_type_852(rest, child, &raw mut (*out).total_stake) }?;
    rest = unsafe { decode_type_857(rest, child, &raw mut (*out).emission_history) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_857<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAlphaBalanceCursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_850(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530050u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_858<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSelectiveMetagraph,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_859(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_859<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSelectiveMetagraph,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_860(rest, child, &raw mut (*out).name) }?;
    rest = unsafe { decode_type_860(rest, child, &raw mut (*out).symbol) }?;
    rest = unsafe { decode_type_861(rest, child, &raw mut (*out).identity) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).network_registered_at) }?;
    rest = unsafe { decode_type_81(rest, child, &raw mut (*out).owner_hotkey) }?;
    rest = unsafe { decode_type_81(rest, child, &raw mut (*out).owner_coldkey) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).block) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).tempo) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).last_step) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).blocks_since_last_step) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).subnet_emission) }?;
    rest = unsafe { decode_type_864(rest, child, &raw mut (*out).alpha_in) }?;
    rest = unsafe { decode_type_864(rest, child, &raw mut (*out).alpha_out) }?;
    rest = unsafe { decode_type_414(rest, child, &raw mut (*out).tao_in) }?;
    rest = unsafe { decode_type_864(rest, child, &raw mut (*out).alpha_out_emission) }?;
    rest = unsafe { decode_type_864(rest, child, &raw mut (*out).alpha_in_emission) }?;
    rest = unsafe { decode_type_414(rest, child, &raw mut (*out).tao_in_emission) }?;
    rest = unsafe { decode_type_864(rest, child, &raw mut (*out).pending_alpha_emission) }?;
    rest = unsafe { decode_type_414(rest, child, &raw mut (*out).pending_root_emission) }?;
    rest = unsafe { decode_type_865(rest, child, &raw mut (*out).subnet_volume) }?;
    rest = unsafe { decode_type_866(rest, child, &raw mut (*out).moving_price) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).rho) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).kappa) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).min_allowed_weights) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).max_weights_limit) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).weights_version) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).weights_rate_limit) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).activity_cutoff) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).max_validators) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).num_uids) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).max_uids) }?;
    rest = unsafe { decode_type_414(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).difficulty) }?;
    rest = unsafe { decode_type_867(rest, child, &raw mut (*out).registration_allowed) }?;
    rest = unsafe { decode_type_867(rest, child, &raw mut (*out).pow_registration_allowed) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).immunity_period) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).min_difficulty) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).max_difficulty) }?;
    rest = unsafe { decode_type_414(rest, child, &raw mut (*out).min_burn) }?;
    rest = unsafe { decode_type_414(rest, child, &raw mut (*out).max_burn) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).adjustment_alpha) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).adjustment_interval) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).target_regs_per_interval) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).max_regs_per_block) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).serving_rate_limit) }?;
    rest = unsafe { decode_type_867(rest, child, &raw mut (*out).commit_reveal_weights_enabled) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).commit_reveal_period) }?;
    rest = unsafe { decode_type_867(rest, child, &raw mut (*out).liquid_alpha_enabled) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).alpha_high) }?;
    rest = unsafe { decode_type_863(rest, child, &raw mut (*out).alpha_low) }?;
    rest = unsafe { decode_type_862(rest, child, &raw mut (*out).bonds_moving_avg) }?;
    rest = unsafe { decode_type_868(rest, child, &raw mut (*out).hotkeys) }?;
    rest = unsafe { decode_type_868(rest, child, &raw mut (*out).coldkeys) }?;
    rest = unsafe { decode_type_869(rest, child, &raw mut (*out).identities) }?;
    rest = unsafe { decode_type_870(rest, child, &raw mut (*out).axons) }?;
    rest = unsafe { decode_type_871(rest, child, &raw mut (*out).active) }?;
    rest = unsafe { decode_type_871(rest, child, &raw mut (*out).validator_permit) }?;
    rest = unsafe { decode_type_872(rest, child, &raw mut (*out).pruning_score) }?;
    rest = unsafe { decode_type_873(rest, child, &raw mut (*out).last_update) }?;
    rest = unsafe { decode_type_874(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_875(rest, child, &raw mut (*out).dividends) }?;
    rest = unsafe { decode_type_875(rest, child, &raw mut (*out).incentives) }?;
    rest = unsafe { decode_type_875(rest, child, &raw mut (*out).consensus) }?;
    rest = unsafe { decode_type_875(rest, child, &raw mut (*out).trust) }?;
    rest = unsafe { decode_type_872(rest, child, &raw mut (*out).rank) }?;
    rest = unsafe { decode_type_873(rest, child, &raw mut (*out).block_at_registration) }?;
    rest = unsafe { decode_type_874(rest, child, &raw mut (*out).alpha_stake) }?;
    rest = unsafe { decode_type_876(rest, child, &raw mut (*out).tao_stake) }?;
    rest = unsafe { decode_type_876(rest, child, &raw mut (*out).total_stake) }?;
    rest = unsafe { decode_type_877(rest, child, &raw mut (*out).tao_dividends_per_hotkey) }?;
    rest = unsafe { decode_type_878(rest, child, &raw mut (*out).alpha_dividends_per_hotkey) }?;
    rest = unsafe { decode_type_872(rest, child, &raw mut (*out).validators) }?;
    rest = unsafe { decode_type_879(rest, child, &raw mut (*out).commitments) }?;
    rest = unsafe { decode_type_874(rest, child, &raw mut (*out).collateral_locked) }?;
    rest = unsafe { decode_type_874(rest, child, &raw mut (*out).collateral_min) }?;
    rest = unsafe { decode_type_874(rest, child, &raw mut (*out).collateral_earned) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_860<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU8Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_840(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_861<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptOptSubnetIdentityV3,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_70(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_862<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU64,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_13(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_863<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU16,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_190(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_864<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptAlphaBalance,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_815(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_865<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU128,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_842(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_866<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptFixedI128,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_355(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_867<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBool,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_868<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptAccountId32Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_183(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_869<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptOptChainIdentityV2Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_846(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_870<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptAxonInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_848(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_871<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBoolCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_536(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_872<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_849(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_873<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_191(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_874<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptAlphaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_850(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_875<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptPerU16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_851(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_876<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_852(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_877<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleAccountId32TaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_853(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_878<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleAccountId32AlphaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_818(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_879<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptTupleAccountId32U8CursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_880(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_880<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U8CursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_881(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530051u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_881<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U8Cursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_840(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_882<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptHyperparamEntryCursor,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_883(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_883<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorHyperparamEntryCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_884(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530052u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_884<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorHyperparamEntry,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).name) }?;
    rest = unsafe { decode_type_885(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_885<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorHyperparamValue,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_10(rest, child, &raw mut (*out).value.bool_) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_190(rest, child, &raw mut (*out).value.u16) }
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_143(rest, child, &raw mut (*out).value.u32) }
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_13(rest, child, &raw mut (*out).value.u64) }
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_842(rest, child, &raw mut (*out).value.u128) }
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_182(rest, child, &raw mut (*out).value.tao_balance) }
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_836(rest, child, &raw mut (*out).value.i32_f32) }
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_59(rest, child, &raw mut (*out).value.u64_f64) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_886<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetEmissionWeightsInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_887(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_887<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetEmissionWeightsInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_191(rest, child, &raw mut (*out).weights) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).recycle) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).owner) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).validator) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).miner) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).root_baseline_share) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).root_share) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).created_via_lease) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_888<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptSubnetEmissionWeightsInfoV2,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_889(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_889<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetEmissionWeightsInfoV2,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_191(rest, child, &raw mut (*out).weights) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).burn) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).recycle) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).owner) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).validator) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).miner) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).root_baseline_share) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).root_share) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).created_via_lease) }?;
    rest = unsafe { decode_type_809(rest, child, &raw mut (*out).gamma_shares) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_890<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleOptU64BoolI128U128I128,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_356(rest, child, &raw mut (*out).field_2) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).field_3) }?;
    rest = unsafe { decode_type_356(rest, child, &raw mut (*out).field_4) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_891<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidI128U128I128U16Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_892(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530053u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_892<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidI128U128I128U16,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_356(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).field_2) }?;
    rest = unsafe { decode_type_356(rest, child, &raw mut (*out).field_3) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).field_4) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_893<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptEmissionGateInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_894(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_894<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEmissionGateInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).raw_price) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).unmatured_u) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).initial_funding_u) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).effective_price) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).price_gate_mult) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).flow_rank) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).flow_gate_mult) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).final_weight) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_895<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEmissionGateInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_894(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530054u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_896<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFlowParams,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_202(rest, child, &raw mut (*out).start_block) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).price_gate_enabled) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).flow_gate_enabled) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).price_maturity_lambda) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).decay_rate) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).maturity_rate) }?;
    rest = unsafe { decode_type_43(rest, child, &raw mut (*out).bar_rank) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).bar_quantile) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).gate_exponent) }?;
    rest = unsafe { decode_type_9(rest, child, &raw mut (*out).temperature) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).burn_bonus_bps) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).flow_lock_bonus_bps) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).short_min_hold) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).cover_cap_bps) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).pending_cover_bps) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_897<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStakeInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_898(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530055u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_898<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStakeInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).coldkey) }?;
    rest = unsafe { decode_type_54(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).stake) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).locked) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).emission) }?;
    rest = unsafe { decode_type_182(rest, child, &raw mut (*out).tao_emission) }?;
    rest = unsafe { decode_type_13(rest, child, &raw mut (*out).drain) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).is_registered) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_899<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32StakeInfoCursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_900(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530056u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_900<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32StakeInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_897(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_901<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptStakeInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_898(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_903<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TupleNetUidStakeAvailabilityCursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_908(input, child, out) }
}

pub unsafe fn decode_type_904<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidStakeAvailabilityCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    unsafe { decode_type_906(input, child, out) }
}

pub unsafe fn decode_type_905<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorStakeAvailability,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).total) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).locked) }?;
    rest = unsafe { decode_type_815(rest, child, &raw mut (*out).available) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_906<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidStakeAvailabilityCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_907(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530057u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_907<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidStakeAvailability,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_905(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_908<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TupleNetUidStakeAvailabilityCursorCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_909(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530058u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_909<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32TupleNetUidStakeAvailabilityCursor,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_904(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_911<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptLockState,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_514(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_912<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptCommitBurnParameters,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_636(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_913<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidAlphaBalanceTaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_914(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530059u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_914<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidAlphaBalanceTaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_915<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketSummary,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).nav_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).spot_nav_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).shares) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).deposited_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).redeemed_tao) }?;
    rest = unsafe { decode_type_916(rest, child, &raw mut (*out).holdings) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_916<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketHoldingCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_917(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353005Au32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_917<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketHolding,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).alpha) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).spot_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).realizable_tao) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_918<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketSummaryCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_915(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353005Bu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_919<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U64TaoBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_920(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353005Cu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_920<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAccountId32U64TaoBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_921<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBasketPosition,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_922(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_922<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketPosition,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).beta) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).beta_total) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).nav_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).value_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).spot_value_tao) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_923<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketPositionCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_922(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353005Du32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_924<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBetaPricing,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_925(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_925<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaPricing,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).spot_price) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).display_price) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).stake_price) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).staker_yield) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).staker_twr) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).bag_index) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).stake_index) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).first_block) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).provisional) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).spot_nav_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).shares) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).display_shares) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_926<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaPricingPage,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_927(rest, child, &raw mut (*out).pricing) }?;
    rest = unsafe { decode_type_81(rest, child, &raw mut (*out).next) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_927<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaPricingCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_925(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353005Eu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_928<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBetaPosition,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_929(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_929<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaPosition,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).beta) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).display_beta) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).display_price) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).value_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).spot_value_tao) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).provisional) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_930<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBetaPositionCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_929(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x4353005Fu32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_931<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketTradingStatus,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).enabled) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).frozen) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).refill_blocks) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).tao_available) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).budget_tao) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_932<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBasketClaimPreview,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_933(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_933<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketClaimPreview,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).owed_shares) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).accrued_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).redeemable_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).forfeited_tao_est) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rows) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rows_to_sell) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).dust_rows) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).swept) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).flushed_credits) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_934<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketClaimPreviewCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_933(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530060u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_935<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptBasketRedeemPreview,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_936(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_936<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBasketRedeemPreview,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).owed_shares) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).shares) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).gross_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).redeemable_tao) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).forfeited_tao_est) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rows) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rows_to_sell) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).dust_rows) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).swept) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_937<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptGammaDepositInfo,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_938(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_938<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGammaDepositInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).hotkey) }?;
    rest = unsafe { decode_type_583(rest, child, &raw mut (*out).deposit) }?;
    rest = unsafe { decode_type_76(rest, child, &raw mut (*out).spendable) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_939<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorGammaDepositInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_938(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530061u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_940<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultTupleAlphaBalanceTaoBalanceGammaBalanceDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_941(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_941<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleAlphaBalanceTaoBalanceGammaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).field_1) }?;
    rest = unsafe { decode_type_76(rest, child, &raw mut (*out).field_2) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_942<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidGammaBalanceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_943(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530062u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_943<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleNetUidGammaBalance,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_76(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_944<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyTypeInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_945(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530063u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_945<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyTypeInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).name) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).index) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).deprecated) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_946<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyFilterInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_947(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530065u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_947<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorProxyFilterInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).proxy_type) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).name) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).deprecated) }?;
    rest = unsafe { decode_type_948(rest, child, &raw mut (*out).filter_mode) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_948<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorFilterMode,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_949(rest, child, &raw mut (*out).value.allow) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_949<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCallInfoCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_950(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530064u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_950<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCallInfo,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).pallet_name) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).pallet_index) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).call_name) }?;
    rest = unsafe { decode_type_2(rest, child, &raw mut (*out).call_index) }?;
    rest = unsafe { decode_type_951(rest, child, &raw mut (*out).constraint) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_951<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptCallConstraint,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_952(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_952<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCallConstraint,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_15(cur, child, &raw mut (*out).value.param_less_than.param_name)
            }?;
            cur =
                unsafe { decode_type_9(cur, child, &raw mut (*out).value.param_less_than.limit) }?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = unsafe {
                decode_type_15(cur, child, &raw mut (*out).value.nested_call_must_be.param_name)
            }?;
            cur = unsafe {
                decode_type_15(cur, child, &raw mut (*out).value.nested_call_must_be.pallet_name)
            }?;
            cur = unsafe {
                decode_type_15(cur, child, &raw mut (*out).value.nested_call_must_be.call_name)
            }?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_953<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBabeConfiguration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).slot_duration) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).epoch_length) }?;
    rest = unsafe { decode_type_556(rest, child, &raw mut (*out).c) }?;
    rest = unsafe { decode_type_954(rest, child, &raw mut (*out).authorities) }?;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).randomness) }?;
    rest = unsafe { decode_type_957(rest, child, &raw mut (*out).allowed_slots) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_954<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSpConsensusBabePublicU64Cursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_955(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530066u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_955<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorTupleSpConsensusBabePublicU64,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_956(rest, child, &raw mut (*out).field_0) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).field_1) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_956<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSpConsensusBabePublic,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_957<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorAllowedSlots,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    let _ = depth;
    match tag {
        0 | 1 | 2 => {
            unsafe { out.write_unaligned(tag) };
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_958<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorEpoch,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).epoch_index) }?;
    rest = unsafe { decode_type_99(rest, child, &raw mut (*out).start_slot) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).duration) }?;
    rest = unsafe { decode_type_954(rest, child, &raw mut (*out).authorities) }?;
    rest = unsafe { decode_type_1(rest, child, &raw mut (*out).randomness) }?;
    rest = unsafe { decode_type_959(rest, child, &raw mut (*out).config) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_959<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBabeEpochConfiguration,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_556(rest, child, &raw mut (*out).c) }?;
    rest = unsafe { decode_type_957(rest, child, &raw mut (*out).allowed_slots) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_960<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptOpaqueKeyOwnershipProof,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_961(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_961<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOpaqueKeyOwnershipProof,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).value) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_963<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorParamsView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).is_shorting_enabled) }?;
    rest = unsafe { decode_type_136(rest, child, &raw mut (*out).short_) }?;
    rest = unsafe { decode_type_137(rest, child, &raw mut (*out).lending) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_964<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptMarketViewV1,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_965(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_965<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMarketViewV1,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).pool_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).pool_alpha) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).spot_price) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).synthetic_outstanding) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).residual_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).short_proceeds_total) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).cap_room) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).staker_yield_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).base_rate_bps) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).long_lift_total) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).long_cap_room) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).long_base_rate_bps) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).in_emission_set) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).is_dissolving) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_966<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptMarketView,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_967(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_967<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorMarketView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).pool_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).pool_alpha) }?;
    rest = unsafe { decode_type_59(rest, child, &raw mut (*out).spot_price) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).synthetic_outstanding) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).residual_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).short_proceeds_total) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).cap_room) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).staker_yield_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).base_rate_bps) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).long_lift_total) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).long_cap_room) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).long_staker_yield_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).long_base_rate_bps) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).in_emission_set) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).is_dissolving) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_968<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptPositionView,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_969(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_969<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPositionView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_718(rest, child, &raw mut (*out).position) }?;
    rest = unsafe { decode_type_0(rest, child, &raw mut (*out).custody) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).notional) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rate_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).ends_from) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).ends_by) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_970<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorPositionViewCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_969(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530067u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_971<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultOpenQuoteDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_972(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_972<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOpenQuote,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).proceeds) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).notional) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).cover) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).min_collateral) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_973<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultCloseQuoteDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_974(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_974<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorCloseQuote,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).interest) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).cost) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).refund) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_975<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongParamsView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).is_longing_enabled) }?;
    rest = unsafe { decode_type_10(rest, child, &raw mut (*out).is_buy_longing_enabled) }?;
    rest = unsafe { decode_type_138(rest, child, &raw mut (*out).long_) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_976<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptLongPositionView,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_977(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_977<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongPositionView,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_722(rest, child, &raw mut (*out).position) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).sale_value) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).rate_bps) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).ends_from) }?;
    rest = unsafe { decode_type_4(rest, child, &raw mut (*out).ends_by) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_978<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongPositionViewCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_977(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530068u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_979<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultLongOpenQuoteDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_980(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_980<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongOpenQuote,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).required_alpha) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_981<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultLongCloseQuoteDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_982(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_982<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorLongCloseQuote,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).interest_burned) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).alpha_sold) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).collateral_returned) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_983<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultBuyLongOpenQuoteDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_984(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_984<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBuyLongOpenQuote,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).required_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).alpha_bought) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_985<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorResultBuyLongCloseQuoteDispatchError,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    unsafe { (&raw mut (*out).kind).write_unaligned(tag) };
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_986(rest, child, &raw mut (*out).value.ok) }
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_27(rest, child, &raw mut (*out).value.err) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_986<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorBuyLongCloseQuote,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).interest_burned) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).interest_alpha_sold) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_tao) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).alpha_sold) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).lifted_alpha) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).collateral_returned) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_987<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetPriceCursor,
) -> Result<&'a [u8], DecodeError> {
    let (len, items_start) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;
    let mut rest = items_start;
    if count > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..count {
            rest = crate::skip::skip_type_988(rest, child)?;
        }
    }
    let consumed = items_start.len().saturating_sub(rest.len());
    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;
    unsafe { out.write_unaligned(support::SeqCursor::new(0x43530069u32, count, slice)) };
    Ok(rest)
}

pub unsafe fn decode_type_988<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSubnetPrice,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_42(rest, child, &raw mut (*out).netuid) }?;
    rest = unsafe { decode_type_7(rest, child, &raw mut (*out).price) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_989<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorSimSwapResult,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).tao_amount) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).alpha_amount) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).tao_fee) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).alpha_fee) }?;
    rest = unsafe { decode_type_6(rest, child, &raw mut (*out).tao_slippage) }?;
    rest = unsafe { decode_type_44(rest, child, &raw mut (*out).alpha_slippage) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_990<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptShieldedTransaction,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_991(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub unsafe fn decode_type_991<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorShieldedTransaction,
) -> Result<&'a [u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = unsafe { decode_type_234(rest, child, &raw mut (*out).key_hash) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).kem_ct) }?;
    rest = unsafe { decode_type_15(rest, child, &raw mut (*out).aead_ct) }?;
    rest = unsafe { decode_type_241(rest, child, &raw mut (*out).nonce) }?;
    let _ = (child, out);
    Ok(rest)
}

pub unsafe fn decode_type_992<'a>(
    input: &'a [u8],
    depth: Depth,
    out: *mut crate::types::BtSubtensorOptFpSelfContainedUncheckedExtrinsic,
) -> Result<&'a [u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            unsafe { (&raw mut (*out).present).write_unaligned(0) };
            Ok(rest)
        }
        1 => {
            unsafe { (&raw mut (*out).present).write_unaligned(1) };
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            unsafe { decode_type_448(rest, child, &raw mut (*out).value) }
        }
        _ => Err(DecodeError::Malformed),
    }
}
