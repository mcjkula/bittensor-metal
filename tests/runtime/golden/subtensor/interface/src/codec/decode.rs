//! Static-dispatch zero-copy SCALE decoders for output-reachable types.

use crate::error::DecodeError;
use bittensor_metadata::depth::Depth;

pub(crate) fn decode_type_0<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AccountId32, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = crate::codec::take_chunk::<32>(input)?;
    Ok((crate::types::AccountId32(bytes), rest))
}

pub(crate) fn decode_type_1<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 32], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<32>(input)
}

pub(crate) fn decode_type_2<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u8, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([byte], rest) = crate::codec::take_chunk::<1>(input)?;
    Ok((byte, rest))
}

pub(crate) fn decode_type_3<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AccountInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_5(cur, child)?;
    Ok((
        crate::types::AccountInfo {
            nonce: f0,
            consumers: f1,
            providers: f2,
            sufficients: f3,
            data: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_4<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u32, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<4>(input)?;
    Ok((u32::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_5<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AccountData, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_6(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_8(cur, child)?;
    Ok((crate::types::AccountData { free: f0, reserved: f1, frozen: f2, flags: f3 }, cur))
}

pub(crate) fn decode_type_6<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TaoBalance, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::TaoBalance(f0), cur))
}

pub(crate) fn decode_type_7<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u64, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<8>(input)?;
    Ok((u64::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_8<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExtraFlags, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_9(cur, child)?;
    Ok((crate::types::ExtraFlags(f0), cur))
}

pub(crate) fn decode_type_9<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u128, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<16>(input)?;
    Ok((u128::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_10<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(bool, &'a [u8]), DecodeError> {
    let _ = depth;
    crate::codec::decode_bool(input)
}

pub(crate) fn decode_type_11<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PerDispatchClassWeight, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_12(cur, child)?;
    let (f2, cur) = decode_type_12(cur, child)?;
    Ok((crate::types::PerDispatchClassWeight { normal: f0, operational: f1, mandatory: f2 }, cur))
}

pub(crate) fn decode_type_12<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Weight, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_13(cur, child)?;
    let (f1, cur) = decode_type_13(cur, child)?;
    Ok((crate::types::Weight { ref_time: f0, proof_size: f1 }, cur))
}

pub(crate) fn decode_type_13<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u64, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u64, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((raw, rest))
}

pub(crate) fn decode_type_14<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::H256, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = crate::codec::take_chunk::<32>(input)?;
    Ok((crate::types::H256(bytes), rest))
}

pub(crate) fn decode_type_15<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    crate::codec::decode_bytes(input, depth)
}

pub(crate) fn decode_type_16<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DigestView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_17(cur, child)?;
    Ok((crate::types::DigestView { logs: f0 }, cur))
}

pub(crate) fn decode_type_17<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::DigestItem<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_18), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_18(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_18), tail))
}

pub(crate) fn decode_type_18<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DigestItem<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_19(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::DigestItem::PreRuntime(f0, f1), cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_19(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::DigestItem::Consensus(f0, f1), cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_19(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::DigestItem::Seal(f0, f1), cur))
        }
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::DigestItem::Other(f0), cur))
        }
        8 => {
            let _ = depth;
            Ok((crate::types::DigestItem::RuntimeEnvironmentUpdated, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_19<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 4], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<4>(input)
}

pub(crate) fn decode_type_20<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::EventRecord<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_21), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_21(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_21), tail))
}

pub(crate) fn decode_type_21<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EventRecord<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_140(cur, child)?;
    let (f1, cur) = decode_type_22(cur, child)?;
    let (f2, cur) = decode_type_52(cur, child)?;
    Ok((crate::types::EventRecord { phase: f0, event: f1, topics: f2 }, cur))
}

pub(crate) fn decode_type_22<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RuntimeEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_23(cur, child)?;
            Ok((crate::types::RuntimeEvent::System(f0), cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_33(cur, child)?;
            Ok((crate::types::RuntimeEvent::Grandpa(f0), cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_38(cur, child)?;
            Ok((crate::types::RuntimeEvent::Balances(f0), cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_40(cur, child)?;
            Ok((crate::types::RuntimeEvent::TransactionPayment(f0), cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_41(cur, child)?;
            Ok((crate::types::RuntimeEvent::SubtensorModule(f0), cur))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_83(cur, child)?;
            Ok((crate::types::RuntimeEvent::Utility(f0), cur))
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_84(cur, child)?;
            Ok((crate::types::RuntimeEvent::Sudo(f0), cur))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_85(cur, child)?;
            Ok((crate::types::RuntimeEvent::Multisig(f0), cur))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_87(cur, child)?;
            Ok((crate::types::RuntimeEvent::Preimage(f0), cur))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_88(cur, child)?;
            Ok((crate::types::RuntimeEvent::Scheduler(f0), cur))
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_91(cur, child)?;
            Ok((crate::types::RuntimeEvent::Proxy(f0), cur))
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_94(cur, child)?;
            Ok((crate::types::RuntimeEvent::Commitments(f0), cur))
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_96(cur, child)?;
            Ok((crate::types::RuntimeEvent::AdminUtils(f0), cur))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_100(cur, child)?;
            Ok((crate::types::RuntimeEvent::SafeMode(f0), cur))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_102(cur, child)?;
            Ok((crate::types::RuntimeEvent::Ethereum(f0), cur))
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_111(cur, child)?;
            Ok((crate::types::RuntimeEvent::Evm(f0), cur))
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_113(cur, child)?;
            Ok((crate::types::RuntimeEvent::BaseFee(f0), cur))
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_117(cur, child)?;
            Ok((crate::types::RuntimeEvent::Drand(f0), cur))
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_118(cur, child)?;
            Ok((crate::types::RuntimeEvent::Crowdloan(f0), cur))
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_120(cur, child)?;
            Ok((crate::types::RuntimeEvent::Swap(f0), cur))
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_121(cur, child)?;
            Ok((crate::types::RuntimeEvent::Contracts(f0), cur))
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_124(cur, child)?;
            Ok((crate::types::RuntimeEvent::MevShield(f0), cur))
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_125(cur, child)?;
            Ok((crate::types::RuntimeEvent::LimitOrders(f0), cur))
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_129(cur, child)?;
            Ok((crate::types::RuntimeEvent::HashedAccounts(f0), cur))
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_130(cur, child)?;
            Ok((crate::types::RuntimeEvent::PqKeys(f0), cur))
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_135(cur, child)?;
            Ok((crate::types::RuntimeEvent::Lending(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_23<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SystemEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_24(cur, child)?;
            Ok((crate::types::SystemEvent::ExtrinsicSuccess { dispatch_info: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_27(cur, child)?;
            let (f1, cur) = decode_type_24(cur, child)?;
            Ok((
                crate::types::SystemEvent::ExtrinsicFailed {
                    dispatch_error: f0,
                    dispatch_info: f1,
                },
                cur,
            ))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::SystemEvent::CodeUpdated, rest))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SystemEvent::NewAccount { account: f0 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SystemEvent::KilledAccount { account: f0 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::SystemEvent::Remarked { sender: f0, hash: f1 }, cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::SystemEvent::UpgradeAuthorized { code_hash: f0, check_version: f1 },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_27(cur, child)?;
            Ok((
                crate::types::SystemEvent::RejectedInvalidAuthorizedUpgrade {
                    code_hash: f0,
                    error: f1,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_24<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DispatchEventInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_25(cur, child)?;
    let (f2, cur) = decode_type_26(cur, child)?;
    Ok((crate::types::DispatchEventInfo { weight: f0, class: f1, pays_fee: f2 }, cur))
}

pub(crate) fn decode_type_25<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DispatchClass, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::DispatchClass::Normal, rest)),
        1 => Ok((crate::types::DispatchClass::Operational, rest)),
        2 => Ok((crate::types::DispatchClass::Mandatory, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_26<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Pays, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::Pays::Yes, rest)),
        1 => Ok((crate::types::Pays::No, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_27<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DispatchError, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::DispatchError::Other, rest))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::DispatchError::CannotLookup, rest))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::DispatchError::BadOrigin, rest))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_28(cur, child)?;
            Ok((crate::types::DispatchError::Module(f0), cur))
        }
        4 => {
            let _ = depth;
            Ok((crate::types::DispatchError::ConsumerRemaining, rest))
        }
        5 => {
            let _ = depth;
            Ok((crate::types::DispatchError::NoProviders, rest))
        }
        6 => {
            let _ = depth;
            Ok((crate::types::DispatchError::TooManyConsumers, rest))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_29(cur, child)?;
            Ok((crate::types::DispatchError::Token(f0), cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_30(cur, child)?;
            Ok((crate::types::DispatchError::Arithmetic(f0), cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_31(cur, child)?;
            Ok((crate::types::DispatchError::Transactional(f0), cur))
        }
        10 => {
            let _ = depth;
            Ok((crate::types::DispatchError::Exhausted, rest))
        }
        11 => {
            let _ = depth;
            Ok((crate::types::DispatchError::Corruption, rest))
        }
        12 => {
            let _ = depth;
            Ok((crate::types::DispatchError::Unavailable, rest))
        }
        13 => {
            let _ = depth;
            Ok((crate::types::DispatchError::RootNotAllowed, rest))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_32(cur, child)?;
            Ok((crate::types::DispatchError::Trie(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_28<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ModuleError, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    let (f1, cur) = decode_type_19(cur, child)?;
    Ok((crate::types::ModuleError { index: f0, error: f1 }, cur))
}

pub(crate) fn decode_type_29<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TokenError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::TokenError::FundsUnavailable, rest)),
        1 => Ok((crate::types::TokenError::OnlyProvider, rest)),
        2 => Ok((crate::types::TokenError::BelowMinimum, rest)),
        3 => Ok((crate::types::TokenError::CannotCreate, rest)),
        4 => Ok((crate::types::TokenError::UnknownAsset, rest)),
        5 => Ok((crate::types::TokenError::Frozen, rest)),
        6 => Ok((crate::types::TokenError::Unsupported, rest)),
        7 => Ok((crate::types::TokenError::CannotCreateHold, rest)),
        8 => Ok((crate::types::TokenError::NotExpendable, rest)),
        9 => Ok((crate::types::TokenError::Blocked, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_30<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ArithmeticError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ArithmeticError::Underflow, rest)),
        1 => Ok((crate::types::ArithmeticError::Overflow, rest)),
        2 => Ok((crate::types::ArithmeticError::DivisionByZero, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_31<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionalError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::TransactionalError::LimitReached, rest)),
        1 => Ok((crate::types::TransactionalError::NoLayer, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_32<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TrieError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::TrieError::InvalidStateRoot, rest)),
        1 => Ok((crate::types::TrieError::IncompleteDatabase, rest)),
        2 => Ok((crate::types::TrieError::ValueAtIncompleteKey, rest)),
        3 => Ok((crate::types::TrieError::DecoderError, rest)),
        4 => Ok((crate::types::TrieError::InvalidHash, rest)),
        5 => Ok((crate::types::TrieError::DuplicateKey, rest)),
        6 => Ok((crate::types::TrieError::ExtraneousNode, rest)),
        7 => Ok((crate::types::TrieError::ExtraneousValue, rest)),
        8 => Ok((crate::types::TrieError::ExtraneousHashReference, rest)),
        9 => Ok((crate::types::TrieError::InvalidChildReference, rest)),
        10 => Ok((crate::types::TrieError::ValueMismatch, rest)),
        11 => Ok((crate::types::TrieError::IncompleteProof, rest)),
        12 => Ok((crate::types::TrieError::RootMismatch, rest)),
        13 => Ok((crate::types::TrieError::DecodeError, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_33<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::GrandpaEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_34(cur, child)?;
            Ok((crate::types::GrandpaEvent::NewAuthorities { authority_set: f0 }, cur))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::GrandpaEvent::Paused, rest))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::GrandpaEvent::Resumed, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_34<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_35), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_35(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_35), tail))
}

pub(crate) fn decode_type_35<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::PqAuthorityId<'a>, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_36(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_36<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PqAuthorityId<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_1(cur, child)?;
            Ok((crate::types::PqAuthorityId::Legacy(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_37(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::PqAuthorityId::Pq { scheme: f0, public: f1 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_37<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ConsensusSchemeId, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        1 => Ok((crate::types::ConsensusSchemeId::SlhDsaShake128S, rest)),
        2 => Ok((crate::types::ConsensusSchemeId::MlDsa44, rest)),
        3 => Ok((crate::types::ConsensusSchemeId::MlDsa65, rest)),
        4 => Ok((crate::types::ConsensusSchemeId::MlDsa87, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_38<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BalancesEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Endowed { account: f0, free_balance: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::DustLost { account: f0, amount: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Transfer { from: f0, to: f1, amount: f2 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::BalanceSet { who: f0, free: f1 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Reserved { who: f0, amount: f1 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Unreserved { who: f0, amount: f1 }, cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_39(cur, child)?;
            Ok((
                crate::types::BalancesEvent::ReserveRepatriated {
                    from: f0,
                    to: f1,
                    amount: f2,
                    destination_status: f3,
                },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Deposit { who: f0, amount: f1 }, cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Withdraw { who: f0, amount: f1 }, cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Slashed { who: f0, amount: f1 }, cur))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Minted { who: f0, amount: f1 }, cur))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Burned { who: f0, amount: f1 }, cur))
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Suspended { who: f0, amount: f1 }, cur))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Restored { who: f0, amount: f1 }, cur))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::BalancesEvent::Upgraded { who: f0 }, cur))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Issued { amount: f0 }, cur))
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Rescinded { amount: f0 }, cur))
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Locked { who: f0, amount: f1 }, cur))
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Unlocked { who: f0, amount: f1 }, cur))
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Frozen { who: f0, amount: f1 }, cur))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::Thawed { who: f0, amount: f1 }, cur))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::BalancesEvent::TotalIssuanceForced { old: f0, new: f1 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_39<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BalanceStatus, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::BalanceStatus::Free, rest)),
        1 => Ok((crate::types::BalanceStatus::Reserved, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_40<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionPaymentEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::TransactionPaymentEvent::TransactionFeePaid {
                    who: f0,
                    actual_fee: f1,
                    tip: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_41<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkAdded(f0, f1), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkRemoved(f0), cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            let (f4, cur) = decode_type_42(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakeAdded(f0, f1, f2, f3, f4, f5), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            let (f4, cur) = decode_type_42(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakeRemoved(f0, f1, f2, f3, f4, f5), cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_42(cur, child)?;
            let (f5, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakeMoved(f0, f1, f2, f3, f4, f5), cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_45(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::WeightsSet(f0, f1), cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::RootWeightsSet(f0), cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::NeuronRegistered(f0, f1, f2), cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::BulkNeuronsRegistered(f0, f1), cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::BulkBalancesSet(f0, f1), cur))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxAllowedUidsSet(f0, f1), cur))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxWeightLimitSet(f0, f1), cur))
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::DifficultySet(f0, f1), cur))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::AdjustmentIntervalSet(f0, f1), cur))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::RegistrationPerIntervalSet(f0, f1), cur))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxRegistrationsPerBlockSet(f0, f1), cur))
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::ActivityCutoffSet(f0, f1), cur))
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::RhoSet(f0, f1), cur))
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_46(cur, child)?;
            Ok((crate::types::SubtensorEvent::AlphaSigmoidSteepnessSet(f0, f1), cur))
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::KappaSet(f0, f1), cur))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinAllowedWeightSet(f0, f1), cur))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::ValidatorPruneLenSet(f0, f1), cur))
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::ScalingLawPowerSet(f0, f1), cur))
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::WeightsSetRateLimitSet(f0, f1), cur))
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::ImmunityPeriodSet(f0, f1), cur))
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::BondsMovingAverageSet(f0, f1), cur))
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::BondsPenaltySet(f0, f1), cur))
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::SubtensorEvent::BondsResetOnSet(f0, f1), cur))
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxAllowedValidatorsSet(f0, f1), cur))
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::AxonServed(f0, f1), cur))
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::PrometheusServed(f0, f1), cur))
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::DelegateAdded(f0, f1, f2), cur))
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::DefaultTakeSet(f0), cur))
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::WeightsVersionKeySet(f0, f1), cur))
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinDifficultySet(f0, f1), cur))
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxDifficultySet(f0, f1), cur))
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::ServingRateLimitSet(f0, f1), cur))
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::BurnSet(f0, f1), cur))
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxBurnSet(f0, f1), cur))
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinBurnSet(f0, f1), cur))
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_2(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxEpochsPerBlockSet(f0), cur))
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::TxRateLimitSet(f0), cur))
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::TxDelegateTakeRateLimitSet(f0), cur))
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::TxChildKeyTakeRateLimitSet(f0), cur))
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::AdminFreezeWindowSet(f0), cur))
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::OwnerHyperparamRateLimitSet(f0), cur))
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinChildKeyTakeSet(f0), cur))
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinChildKeyTakePerSubnetSet(f0, f1), cur))
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxChildKeyTakeSet(f0), cur))
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::ChildKeyTakeSet(f0, f1), cur))
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_48(cur, child)?;
            Ok((crate::types::SubtensorEvent::Sudid(f0), cur))
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::SubtensorEvent::RegistrationAllowed(f0, f1), cur))
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::SubtensorEvent::PowRegistrationAllowed(f0, f1), cur))
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::TempoSet(f0, f1), cur))
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::RaoRecycledForRegistrationSet(f0, f1), cur))
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakeThresholdSet(f0), cur))
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::AdjustmentAlphaSet(f0, f1), cur))
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::Faucet(f0, f1), cur))
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::SubnetOwnerCutSet(f0), cur))
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkRateLimitSet(f0), cur))
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkImmunityPeriodSet(f0), cur))
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::StartCallDelaySet(f0), cur))
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkMinLockCostSet(f0), cur))
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::SubnetLimitSet(f0), cur))
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkLockCostReductionIntervalSet(f0), cur))
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::TakeDecreased(f0, f1, f2), cur))
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::TakeIncreased(f0, f1, f2), cur))
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::HotkeySwapped {
                    coldkey: f0,
                    old_hotkey: f1,
                    new_hotkey: f2,
                },
                cur,
            ))
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxDelegateTakeSet(f0), cur))
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_47(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinDelegateTakeSet(f0), cur))
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_14(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::ColdkeySwapAnnounced {
                    who: f0,
                    new_coldkey_hash: f1,
                },
                cur,
            ))
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::ColdkeySwapReset { who: f0 }, cur))
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::ColdkeySwapped { old_coldkey: f0, new_coldkey: f1 },
                cur,
            ))
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::ColdkeySwapDisputed { coldkey: f0 }, cur))
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::AllBalanceUnstakedAndTransferredToNewColdkey {
                    current_coldkey: f0,
                    new_coldkey: f1,
                    total_balance: f2,
                },
                cur,
            ))
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::ArbitrationPeriodExtended { coldkey: f0 }, cur))
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_50(cur, child)?;
            Ok((crate::types::SubtensorEvent::SetChildrenScheduled(f0, f1, f2, f3), cur))
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_50(cur, child)?;
            Ok((crate::types::SubtensorEvent::SetChildren(f0, f1, f2), cur))
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::ChainIdentitySet(f0), cur))
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::SubnetIdentitySet(f0), cur))
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::SubnetIdentityRemoved(f0), cur))
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::DissolveNetworkScheduled {
                    account: f0,
                    netuid: f1,
                    execution_block: f2,
                },
                cur,
            ))
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SubtensorEvent::ColdkeySwapAnnouncementDelaySet(f0), cur))
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SubtensorEvent::ColdkeySwapReannouncementDelaySet(f0), cur))
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SubtensorEvent::DissolveNetworkScheduleDurationSet(f0), cur))
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_45(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::SubtensorEvent::Crv3WeightsCommitted(f0, f1, f2), cur))
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_45(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::SubtensorEvent::WeightsCommitted(f0, f1, f2), cur))
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_45(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::SubtensorEvent::WeightsRevealed(f0, f1, f2), cur))
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_52(cur, child)?;
            Ok((crate::types::SubtensorEvent::WeightsBatchRevealed(f0, f1, f2), cur))
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_53(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::BatchWeightsCompleted(f0, f1), cur))
        }
        90 => {
            let _ = depth;
            Ok((crate::types::SubtensorEvent::BatchCompletedWithErrors, rest))
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_27(cur, child)?;
            Ok((crate::types::SubtensorEvent::BatchWeightItemFailed(f0, f1), cur))
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            let (f4, cur) = decode_type_42(cur, child)?;
            let (f5, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakeTransferred(f0, f1, f2, f3, f4, f5), cur))
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            let (f4, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakeSwapped(f0, f1, f2, f3, f4), cur))
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::SubtensorEvent::TransferToggle(f0, f1), cur))
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::SubnetOwnerHotkeySet(f0, f1), cur))
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::FirstEmissionBlockNumberSet(f0, f1), cur))
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::AlphaRecycled(f0, f1, f2, f3), cur))
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::AlphaBurned(f0, f1, f2, f3), cur))
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_55(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::EvmKeyAssociated {
                    netuid: f0,
                    hotkey: f1,
                    evm_key: f2,
                    block_associated: f3,
                },
                cur,
            ))
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::Crv3WeightsRevealed(f0, f1), cur))
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::CommitRevealPeriodsSet(f0, f1), cur))
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::SubtensorEvent::CommitRevealEnabled(f0, f1), cur))
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::HotkeySwappedOnSubnet {
                    coldkey: f0,
                    old_hotkey: f1,
                    new_hotkey: f2,
                    netuid: f3,
                },
                cur,
            ))
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_57(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetLeaseCreated {
                    beneficiary: f0,
                    lease_id: f1,
                    netuid: f2,
                    end_block: f3,
                },
                cur,
            ))
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetLeaseTerminated { beneficiary: f0, netuid: f1 },
                cur,
            ))
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::SubtensorEvent::SymbolUpdated { netuid: f0, symbol: f1 }, cur))
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::CommitRevealVersionSet(f0), cur))
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_45(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::TimelockedWeightsCommitted(f0, f1, f2, f3), cur))
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_45(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::TimelockedWeightsRevealed(f0, f1), cur))
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::AutoStakeAdded {
                    netuid: f0,
                    destination: f1,
                    hotkey: f2,
                    owner: f3,
                    incentive: f4,
                },
                cur,
            ))
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_45(cur, child)?;
            let (f1, cur) = decode_type_58(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::IncentiveAlphaEmittedToMiners {
                    netuid: f0,
                    emissions: f1,
                },
                cur,
            ))
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinAllowedUidsSet(f0, f1), cur))
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::AutoStakeDestinationSet {
                    coldkey: f0,
                    netuid: f1,
                    hotkey: f2,
                },
                cur,
            ))
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::MinNonImmuneUidsSet(f0, f1), cur))
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SubtensorEvent::RootClaimed { coldkey: f0, tao: f1 }, cur))
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketDeposited { hotkey: f0, tao: f1, shares: f2 },
                cur,
            ))
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketStakedIn {
                    hotkey: f0,
                    coldkey: f1,
                    tao: f2,
                    value: f3,
                    shares: f4,
                },
                cur,
            ))
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketClaimed { hotkey: f0, coldkey: f1, tao: f2 },
                cur,
            ))
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketHoldingConverted {
                    hotkey: f0,
                    netuid: f1,
                    tao: f2,
                },
                cur,
            ))
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::VotingPowerTrackingEnabled { netuid: f0 }, cur))
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::VotingPowerTrackingDisableScheduled {
                    netuid: f0,
                    disable_at_block: f1,
                },
                cur,
            ))
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::VotingPowerTrackingDisabled { netuid: f0 }, cur))
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::VotingPowerEmaAlphaSet { netuid: f0, alpha: f1 },
                cur,
            ))
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetLeaseDividendsDistributed {
                    lease_id: f0,
                    contributor: f1,
                    alpha: f2,
                },
                cur,
            ))
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::AddStakeBurn {
                    netuid: f0,
                    hotkey: f1,
                    amount: f2,
                    alpha: f3,
                },
                cur,
            ))
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::SubtensorEvent::NetworkDissolveCleanupCompleted { netuid: f0 }, cur))
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::ColdkeySwapCleared { who: f0 }, cur))
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::TransactionFeePaidWithAlpha {
                    who: f0,
                    netuid: f1,
                    alpha_fee: f2,
                    tao_amount: f3,
                },
                cur,
            ))
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BurnHalfLifeSet { netuid: f0, burn_half_life: f1 },
                cur,
            ))
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_59(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BurnIncreaseMultSet {
                    netuid: f0,
                    burn_increase_mult: f1,
                },
                cur,
            ))
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::AutoParentDelegationEnabledSet {
                    hotkey: f0,
                    enabled: f1,
                },
                cur,
            ))
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::StakeLocked {
                    coldkey: f0,
                    hotkey: f1,
                    netuid: f2,
                    amount: f3,
                },
                cur,
            ))
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::StakeUnlocked {
                    coldkey: f0,
                    hotkey: f1,
                    netuid: f2,
                    amount: f3,
                },
                cur,
            ))
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::LockMoved {
                    coldkey: f0,
                    origin_hotkey: f1,
                    destination_hotkey: f2,
                    netuid: f3,
                },
                cur,
            ))
        }
        135 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::ActivityCutoffFactorMilliSet {
                    netuid: f0,
                    factor_milli: f1,
                },
                cur,
            ))
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::EpochTriggered { netuid: f0, by: f1, fires_at: f2 },
                cur,
            ))
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::EpochDeferred {
                    netuid: f0,
                    from_block: f1,
                    to_block: f2,
                },
                cur,
            ))
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::EpochSkipped { netuid: f0, block: f1 }, cur))
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetOwnerChanged {
                    netuid: f0,
                    old_coldkey: f1,
                    new_coldkey: f2,
                },
                cur,
            ))
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::PerpetualLockUpdated {
                    coldkey: f0,
                    netuid: f1,
                    enabled: f2,
                },
                cur,
            ))
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_43(cur, child)?;
            let (f3, cur) = decode_type_70(cur, child)?;
            let (f4, cur) = decode_type_6(cur, child)?;
            let (f5, cur) = decode_type_59(cur, child)?;
            let (f6, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::NetworkRegistrationQueued {
                    coldkey: f0,
                    hotkey: f1,
                    mechid: f2,
                    identity: f3,
                    lock_amount: f4,
                    median_subnet_alpha_price: f5,
                    registration_block: f6,
                },
                cur,
            ))
        }
        142 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::RejectLockedAlphaUpdated { coldkey: f0, enabled: f1 },
                cur,
            ))
        }
        143 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_42(cur, child)?;
            let (f5, cur) = decode_type_42(cur, child)?;
            let (f6, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::StakeAndHotkeyTransferred {
                    origin_coldkey: f0,
                    destination_coldkey: f1,
                    origin_hotkey: f2,
                    destination_hotkey: f3,
                    origin_netuid: f4,
                    destination_netuid: f5,
                    amount: f6,
                },
                cur,
            ))
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::CollateralLocked {
                    netuid: f0,
                    hotkey: f1,
                    locked: f2,
                    total_locked: f3,
                },
                cur,
            ))
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::MinCollateralSet {
                    netuid: f0,
                    hotkey: f1,
                    min_locked: f2,
                },
                cur,
            ))
        }
        146 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_72(cur, child)?;
            Ok((crate::types::SubtensorEvent::LiquidAlphaConsensusModeSet(f0, f1), cur))
        }
        147 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::BetaBaselineStamped { hotkey: f0 }, cur))
        }
        148 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketAlphaWrittenOff {
                    hotkey: f0,
                    netuid: f1,
                    alpha: f2,
                },
                cur,
            ))
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetLeaseDividendSkipped {
                    lease_id: f0,
                    contributor: f1,
                    alpha: f2,
                },
                cur,
            ))
        }
        150 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SharePoolDenominatorReconciled {
                    hotkey: f0,
                    netuid: f1,
                },
                cur,
            ))
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            let (f4, cur) = decode_type_6(cur, child)?;
            let (f5, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketSwapped {
                    hotkey: f0,
                    origin_netuid: f1,
                    destination_netuid: f2,
                    alpha_sold: f3,
                    tao_mid: f4,
                    alpha_bought: f5,
                },
                cur,
            ))
        }
        152 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketClaimDustSkipped {
                    hotkey: f0,
                    coldkey: f1,
                    rows: f2,
                    forfeited_tao_est: f3,
                },
                cur,
            ))
        }
        153 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            let (f3, cur) = decode_type_27(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::NetworkRegistrationCancelled {
                    coldkey: f0,
                    hotkey: f1,
                    lock_id: f2,
                    error: f3,
                },
                cur,
            ))
        }
        154 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_73(cur, child)?;
            Ok((crate::types::SubtensorEvent::EpochConsensusSet(f0, f1), cur))
        }
        155 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            let (f2, cur) = decode_type_43(cur, child)?;
            let (f3, cur) = decode_type_43(cur, child)?;
            let (f4, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::NullUidsPruningProgress {
                    netuid: f0,
                    target: f1,
                    remaining: f2,
                    removed: f3,
                    cleared_commits: f4,
                },
                cur,
            ))
        }
        156 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::RejectStakingHotkeyGrowthUpdated {
                    coldkey: f0,
                    enabled: f1,
                },
                cur,
            ))
        }
        157 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_42(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::HotkeySwapStakeRetained {
                    coldkey: f0,
                    old_hotkey: f1,
                    new_hotkey: f2,
                    netuid: f3,
                },
                cur,
            ))
        }
        158 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_74(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetEmissionWeightsSet { netuid: f0, weights: f1 },
                cur,
            ))
        }
        159 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::TaoUsdPriceFed { price: f0 }, cur))
        }
        160 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_75(cur, child)?;
            let (f4, cur) = decode_type_6(cur, child)?;
            let (f5, cur) = decode_type_44(cur, child)?;
            let (f6, cur) = decode_type_6(cur, child)?;
            let (f7, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaMinted {
                    netuid: f0,
                    coldkey: f1,
                    hotkey: f2,
                    daily_spend_cap: f3,
                    tao: f4,
                    alpha: f5,
                    value: f6,
                    gamma: f7,
                },
                cur,
            ))
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaMoved {
                    netuid: f0,
                    coldkey: f1,
                    origin_hotkey: f2,
                    destination_hotkey: f3,
                    amount: f4,
                },
                cur,
            ))
        }
        162 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaDepositClosed {
                    netuid: f0,
                    coldkey: f1,
                    hotkey: f2,
                },
                cur,
            ))
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaDepositSpenderSet {
                    netuid: f0,
                    coldkey: f1,
                    hotkey: f2,
                    spender: f3,
                },
                cur,
            ))
        }
        164 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_75(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaDepositDailySpendCapSet {
                    netuid: f0,
                    coldkey: f1,
                    hotkey: f2,
                    daily_spend_cap: f3,
                },
                cur,
            ))
        }
        165 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaSpent {
                    netuid: f0,
                    hotkey: f1,
                    service: f2,
                    amount: f3,
                },
                cur,
            ))
        }
        166 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_76(cur, child)?;
            let (f4, cur) = decode_type_1(cur, child)?;
            let (f5, cur) = decode_type_27(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaSpendSkipped {
                    netuid: f0,
                    hotkey: f1,
                    spender: f2,
                    amount: f3,
                    reference: f4,
                    reason: f5,
                },
                cur,
            ))
        }
        167 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_77(cur, child)?;
            Ok((crate::types::SubtensorEvent::ServiceSet { netuid: f0, hotkey: f1, url: f2 }, cur))
        }
        168 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::ServiceRemoved { netuid: f0, hotkey: f1 }, cur))
        }
        169 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_78(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetGammaEmissionSet { netuid: f0, shares: f1 },
                cur,
            ))
        }
        170 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_44(cur, child)?;
            let (f5, cur) = decode_type_6(cur, child)?;
            let (f6, cur) = decode_type_44(cur, child)?;
            let (f7, cur) = decode_type_6(cur, child)?;
            let (f8, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaEmissionMinted {
                    netuid: f0,
                    target: f1,
                    coldkey: f2,
                    hotkey: f3,
                    alpha_sold: f4,
                    tao: f5,
                    alpha: f6,
                    value: f7,
                    gamma: f8,
                },
                cur,
            ))
        }
        171 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_2(cur, child)?;
            Ok((crate::types::SubtensorEvent::MaxTimelockedCommitsPerHotkeySet(f0, f1), cur))
        }
        172 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_80(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_81(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::MechWeightDelegateSet {
                    netuid: f0,
                    mecid: f1,
                    hotkey: f2,
                    delegate: f3,
                },
                cur,
            ))
        }
        173 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_75(cur, child)?;
            let (f4, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaDeposited {
                    netuid: f0,
                    coldkey: f1,
                    hotkey: f2,
                    daily_spend_cap: f3,
                    amount: f4,
                },
                cur,
            ))
        }
        174 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaWithdrawn {
                    netuid: f0,
                    coldkey: f1,
                    hotkey: f2,
                    amount: f3,
                },
                cur,
            ))
        }
        175 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_81(cur, child)?;
            let (f4, cur) = decode_type_81(cur, child)?;
            let (f5, cur) = decode_type_76(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::GammaTransferred {
                    netuid: f0,
                    origin_coldkey: f1,
                    destination_coldkey: f2,
                    origin_hotkey: f3,
                    destination_hotkey: f4,
                    amount: f5,
                },
                cur,
            ))
        }
        176 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SubtensorEvent::HotkeyDisassociated { coldkey: f0, hotkey: f1 }, cur))
        }
        177 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorEvent::PoolLiquidityTaxBpsSet { bps: f0 }, cur))
        }
        178 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            let (f4, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::PoolLiquidityTaxed {
                    netuid: f0,
                    start_block: f1,
                    end_block: f2,
                    tao_burned: f3,
                    alpha_burned: f4,
                },
                cur,
            ))
        }
        179 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::SubtensorEvent::StakerYieldHalfLifeBlocksSet { blocks: f0 }, cur))
        }
        180 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_82(cur, child)?;
            Ok((crate::types::SubtensorEvent::TaoRemovalModeSet { mode: f0 }, cur))
        }
        181 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_44(cur, child)?;
            let (f2, cur) = decode_type_44(cur, child)?;
            let (f3, cur) = decode_type_4(cur, child)?;
            let (f4, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::StakerYieldSample {
                    netuid: f0,
                    paid: f1,
                    stake: f2,
                    instant_bps: f3,
                    ema_bps: f4,
                },
                cur,
            ))
        }
        182 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_44(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::LendingBuyLongLockReduced {
                    coldkey: f0,
                    hotkey: f1,
                    netuid: f2,
                    amount: f3,
                },
                cur,
            ))
        }
        183 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_15(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::SubnetOwnerRemark {
                    netuid: f0,
                    owner: f1,
                    remark: f2,
                },
                cur,
            ))
        }
        184 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::BasketRedeemed {
                    hotkey: f0,
                    coldkey: f1,
                    shares: f2,
                    tao: f3,
                    remaining_shares: f4,
                },
                cur,
            ))
        }
        185 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_81(cur, child)?;
            Ok((
                crate::types::SubtensorEvent::ColdkeySwapAllowedFromSet {
                    destination_coldkey: f0,
                    source_coldkey: f1,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_42<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NetUid, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = crate::codec::take_chunk::<2>(input)?;
    Ok((crate::types::NetUid::new(u16::from_le_bytes(bytes)), rest))
}

pub(crate) fn decode_type_43<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u16, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<2>(input)?;
    Ok((u16::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_44<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AlphaBalance, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::AlphaBalance(f0), cur))
}

pub(crate) fn decode_type_45<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NetUidStorageIndex, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = crate::codec::take_chunk::<2>(input)?;
    Ok((crate::types::NetUidStorageIndex::new(u16::from_le_bytes(bytes)), rest))
}

pub(crate) fn decode_type_46<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(i16, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<2>(input)?;
    Ok((i16::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_47<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PerU16, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_43(cur, child)?;
    Ok((crate::types::PerU16(f0), cur))
}

pub(crate) fn decode_type_48<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Result<(), crate::types::DispatchError>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok((Ok(()), rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_49<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((), &'a [u8]), DecodeError> {
    let _ = depth;
    Ok(((), input))
}

pub(crate) fn decode_type_50<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u64, crate::types::AccountId32)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_51), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_51(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_51), tail))
}

pub(crate) fn decode_type_51<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, crate::types::AccountId32), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_0(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_52<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::H256>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_14), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_14(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_14), tail))
}

pub(crate) fn decode_type_53<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::NetUid>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_54), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_54(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_54), tail))
}

pub(crate) fn decode_type_54<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NetUid, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u16, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((crate::types::NetUid::new(raw), rest))
}

pub(crate) fn decode_type_55<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::H160, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = crate::codec::take_chunk::<20>(input)?;
    Ok((crate::types::H160(bytes), rest))
}

pub(crate) fn decode_type_56<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 20], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<20>(input)
}

pub(crate) fn decode_type_57<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u32>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_4(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_58<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AlphaBalance>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_44), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_44(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_44), tail))
}

pub(crate) fn decode_type_59<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubstrateFixedU128, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_9(cur, child)?;
    Ok((crate::types::SubstrateFixedU128 { bits: f0 }, cur))
}

pub(crate) fn decode_type_70<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetIdentityV3<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_71(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_71<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetIdentityV3<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    let (f1, cur) = decode_type_15(cur, child)?;
    let (f2, cur) = decode_type_15(cur, child)?;
    let (f3, cur) = decode_type_15(cur, child)?;
    let (f4, cur) = decode_type_15(cur, child)?;
    let (f5, cur) = decode_type_15(cur, child)?;
    let (f6, cur) = decode_type_15(cur, child)?;
    let (f7, cur) = decode_type_15(cur, child)?;
    Ok((
        crate::types::SubnetIdentityV3 {
            subnet_name: f0,
            github_repo: f1,
            subnet_contact: f2,
            subnet_url: f3,
            discord: f4,
            description: f5,
            logo_url: f6,
            additional: f7,
        },
        cur,
    ))
}

pub(crate) fn decode_type_72<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ConsensusMode, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ConsensusMode::Current, rest)),
        1 => Ok((crate::types::ConsensusMode::Previous, rest)),
        2 => Ok((crate::types::ConsensusMode::Auto, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_73<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EpochConsensus, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::EpochConsensus::Yuma, rest)),
        1 => Ok((crate::types::EpochConsensus::Null, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_74<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u64>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_7), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_7(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_7), tail))
}

pub(crate) fn decode_type_75<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::GammaBalance>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_76(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_76<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::GammaBalance, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::GammaBalance(f0), cur))
}

pub(crate) fn decode_type_77<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_78<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_79), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_79(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_79), tail))
}

pub(crate) fn decode_type_79<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_80<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MechId, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    Ok((crate::types::MechId(f0), cur))
}

pub(crate) fn decode_type_81<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::AccountId32>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_0(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_82<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TaoRemovalMode, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::TaoRemovalMode::Burn, rest)),
        1 => Ok((crate::types::TaoRemovalMode::Recycle, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_83<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorUtilityEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_27(cur, child)?;
            Ok((
                crate::types::SubtensorUtilityEvent::BatchInterrupted { index: f0, error: f1 },
                cur,
            ))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::SubtensorUtilityEvent::BatchCompleted, rest))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::SubtensorUtilityEvent::BatchCompletedWithErrors, rest))
        }
        3 => {
            let _ = depth;
            Ok((crate::types::SubtensorUtilityEvent::ItemCompleted, rest))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_27(cur, child)?;
            Ok((crate::types::SubtensorUtilityEvent::ItemFailed { error: f0 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_48(cur, child)?;
            Ok((crate::types::SubtensorUtilityEvent::DispatchedAs { result: f0 }, cur))
        }
        6 => {
            let _ = depth;
            Ok((crate::types::SubtensorUtilityEvent::IfElseMainSuccess, rest))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_27(cur, child)?;
            Ok((crate::types::SubtensorUtilityEvent::IfElseFallbackCalled { main_error: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_84<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SudoEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_48(cur, child)?;
            Ok((crate::types::SudoEvent::Sudid { sudo_result: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_81(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::SudoEvent::KeyChanged { old: f0, new: f1 }, cur))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::SudoEvent::KeyRemoved, rest))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_48(cur, child)?;
            Ok((crate::types::SudoEvent::SudoAsDone { sudo_result: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_85<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MultisigEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_1(cur, child)?;
            Ok((
                crate::types::MultisigEvent::NewMultisig {
                    approving: f0,
                    multisig: f1,
                    call_hash: f2,
                },
                cur,
            ))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_86(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_1(cur, child)?;
            Ok((
                crate::types::MultisigEvent::MultisigApproval {
                    approving: f0,
                    timepoint: f1,
                    multisig: f2,
                    call_hash: f3,
                },
                cur,
            ))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_86(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_1(cur, child)?;
            let (f4, cur) = decode_type_48(cur, child)?;
            Ok((
                crate::types::MultisigEvent::MultisigExecuted {
                    approving: f0,
                    timepoint: f1,
                    multisig: f2,
                    call_hash: f3,
                    result: f4,
                },
                cur,
            ))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_86(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_1(cur, child)?;
            Ok((
                crate::types::MultisigEvent::MultisigCancelled {
                    cancelling: f0,
                    timepoint: f1,
                    multisig: f2,
                    call_hash: f3,
                },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_1(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::MultisigEvent::DepositPoked {
                    who: f0,
                    call_hash: f1,
                    old_deposit: f2,
                    new_deposit: f3,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_86<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Timepoint, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::Timepoint { height: f0, index: f1 }, cur))
}

pub(crate) fn decode_type_87<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PreimageEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::PreimageEvent::Noted { hash: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::PreimageEvent::Requested { hash: f0 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::PreimageEvent::Cleared { hash: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_88<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SchedulerEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SchedulerEvent::Scheduled { when: f0, index: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SchedulerEvent::Canceled { when: f0, index: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            let (f2, cur) = decode_type_48(cur, child)?;
            Ok((crate::types::SchedulerEvent::Dispatched { task: f0, id: f1, result: f2 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            let (f3, cur) = decode_type_2(cur, child)?;
            Ok((
                crate::types::SchedulerEvent::RetrySet {
                    task: f0,
                    id: f1,
                    period: f2,
                    retries: f3,
                },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            Ok((crate::types::SchedulerEvent::RetryCancelled { task: f0, id: f1 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            Ok((crate::types::SchedulerEvent::CallUnavailable { task: f0, id: f1 }, cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            Ok((crate::types::SchedulerEvent::PeriodicFailed { task: f0, id: f1 }, cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            Ok((crate::types::SchedulerEvent::RetryFailed { task: f0, id: f1 }, cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_89(cur, child)?;
            let (f1, cur) = decode_type_90(cur, child)?;
            Ok((crate::types::SchedulerEvent::PermanentlyOverweight { task: f0, id: f1 }, cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SchedulerEvent::AgendaIncomplete { when: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_89<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u32, u32), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_4(cur, child)?;
    let (e1, cur) = decode_type_4(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_90<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<[u8; 32]>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_1(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_91<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorProxyEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_48(cur, child)?;
            Ok((crate::types::SubtensorProxyEvent::ProxyExecuted { result: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_92(cur, child)?;
            let (f3, cur) = decode_type_43(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::PureCreated {
                    pure: f0,
                    who: f1,
                    proxy_type: f2,
                    disambiguation_index: f3,
                },
                cur,
            ))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_92(cur, child)?;
            let (f3, cur) = decode_type_43(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::PureKilled {
                    pure: f0,
                    spawner: f1,
                    proxy_type: f2,
                    disambiguation_index: f3,
                },
                cur,
            ))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::Announced { real: f0, proxy: f1, call_hash: f2 },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_92(cur, child)?;
            let (f3, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::ProxyAdded {
                    delegator: f0,
                    delegatee: f1,
                    proxy_type: f2,
                    delay: f3,
                },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_92(cur, child)?;
            let (f3, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::ProxyRemoved {
                    delegator: f0,
                    delegatee: f1,
                    proxy_type: f2,
                    delay: f3,
                },
                cur,
            ))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_93(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::DepositPoked {
                    who: f0,
                    kind: f1,
                    old_deposit: f2,
                    new_deposit: f3,
                },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::SubtensorProxyEvent::RealPaysFeeSet {
                    real: f0,
                    delegate: f1,
                    pays_fee: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_92<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ProxyType, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ProxyType::Any, rest)),
        1 => Ok((crate::types::ProxyType::Owner, rest)),
        2 => Ok((crate::types::ProxyType::NonCritical, rest)),
        3 => Ok((crate::types::ProxyType::NonTransfer, rest)),
        4 => Ok((crate::types::ProxyType::Senate, rest)),
        5 => Ok((crate::types::ProxyType::NonFungible, rest)),
        6 => Ok((crate::types::ProxyType::Triumvirate, rest)),
        7 => Ok((crate::types::ProxyType::Governance, rest)),
        8 => Ok((crate::types::ProxyType::Staking, rest)),
        9 => Ok((crate::types::ProxyType::Registration, rest)),
        10 => Ok((crate::types::ProxyType::Transfer, rest)),
        11 => Ok((crate::types::ProxyType::SmallTransfer, rest)),
        12 => Ok((crate::types::ProxyType::RootWeights, rest)),
        13 => Ok((crate::types::ProxyType::ChildKeys, rest)),
        14 => Ok((crate::types::ProxyType::SudoUncheckedSetCode, rest)),
        15 => Ok((crate::types::ProxyType::SwapHotkey, rest)),
        16 => Ok((crate::types::ProxyType::SubnetLeaseBeneficiary, rest)),
        17 => Ok((crate::types::ProxyType::RootClaim, rest)),
        18 => Ok((crate::types::ProxyType::BasketTrading, rest)),
        19 => Ok((crate::types::ProxyType::Validate, rest)),
        20 => Ok((crate::types::ProxyType::Weights, rest)),
        21 => Ok((crate::types::ProxyType::Lock, rest)),
        22 => Ok((crate::types::ProxyType::GammaSpend, rest)),
        23 => Ok((crate::types::ProxyType::Lending, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_93<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DepositKind, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::DepositKind::Proxies, rest)),
        1 => Ok((crate::types::DepositKind::Announcements, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_94<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CommitmentsEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::CommitmentsEvent::Commitment { netuid: f0, who: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::CommitmentsEvent::TimelockCommitment {
                    netuid: f0,
                    who: f1,
                    reveal_round: f2,
                },
                cur,
            ))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::CommitmentsEvent::CommitmentRevealed { netuid: f0, who: f1 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_95(cur, child)?;
            Ok((
                crate::types::CommitmentsEvent::CommitmentRevealFailed {
                    netuid: f0,
                    who: f1,
                    reveal_round: f2,
                    error: f3,
                },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_80(cur, child)?;
            let (f2, cur) = decode_type_2(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_0(cur, child)?;
            let (f5, cur) = decode_type_6(cur, child)?;
            let (f6, cur) = decode_type_44(cur, child)?;
            let (f7, cur) = decode_type_6(cur, child)?;
            let (f8, cur) = decode_type_7(cur, child)?;
            let (f9, cur) = decode_type_1(cur, child)?;
            Ok((
                crate::types::CommitmentsEvent::CommitmentBurned {
                    netuid: f0,
                    mecid: f1,
                    channel: f2,
                    hotkey: f3,
                    coldkey: f4,
                    tao: f5,
                    alpha_recycled: f6,
                    new_price: f7,
                    seq: f8,
                    content_hash: f9,
                },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_80(cur, child)?;
            let (f2, cur) = decode_type_2(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::CommitmentsEvent::ChannelCommitmentRevealed {
                    netuid: f0,
                    mecid: f1,
                    channel: f2,
                    hotkey: f3,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_95<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RevealFailure, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::RevealFailure::SignatureDeserialize, rest)),
        1 => Ok((crate::types::RevealFailure::CiphertextDeserialize, rest)),
        2 => Ok((crate::types::RevealFailure::Decrypt, rest)),
        3 => Ok((crate::types::RevealFailure::EmptyPlaintext, rest)),
        4 => Ok((crate::types::RevealFailure::PulseExpired, rest)),
        5 => Ok((crate::types::RevealFailure::RoundMismatch, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_96<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AdminUtilsEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_97(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::PrecompileUpdated { precompile_id: f0, enabled: f1 },
                cur,
            ))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::Yuma3EnableToggled { netuid: f0, enabled: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BondsResetToggled { netuid: f0, enabled: f1 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::BurnHalfLifeSet { netuid: f0, burn_half_life: f1 },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_59(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::BurnIncreaseMultSet {
                    netuid: f0,
                    burn_increase_mult: f1,
                },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::SubnetEmissionEnabledSet { netuid: f0, enabled: f1 },
                cur,
            ))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::CollateralLockShareSet {
                    netuid: f0,
                    lock_share: f1,
                },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_59(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::CollateralDrainRatioSet {
                    netuid: f0,
                    drain_ratio: f1,
                },
                cur,
            ))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketConcentrationCapSet { cap: f0 }, cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketTradingToggled { enabled: f0 }, cur))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::BasketTradingFrozenSet { hotkey: f0, frozen: f1 },
                cur,
            ))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketDailyTurnoverCapSet { cap: f0 }, cur))
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketLiquidityCapSet { cap: f0 }, cur))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::BasketClaimDustSet {
                    row_cap_rao: f0,
                    row_bps: f1,
                    slice_rao: f2,
                    forfeit_cap_rao: f3,
                },
                cur,
            ))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketMinTradeTaoSet { min_trade_rao: f0 }, cur))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::HashedAccountsToggled { enabled: f0 }, cur))
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_81(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::TaoUsdPriceOracleSet { oracle: f0 }, cur))
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::SubnetGammaEnabledSet { netuid: f0, enabled: f1 },
                cur,
            ))
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::GammaEnabledSet { enabled: f0 }, cur))
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::HashedAccountRegistrationDepositSet { value: f0 },
                cur,
            ))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::SubnetGammaEmissionWhitelistedSet {
                    netuid: f0,
                    whitelisted: f1,
                },
                cur,
            ))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketTradeMaxSlippageBpsSet { bps: f0 }, cur))
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketTradeRefillBlocksSet { blocks: f0 }, cur))
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_98(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::BasketTradePriceReferenceSet { reference: f0 }, cur))
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::SubnetEmissionWeightsRateLimitSet { rate_limit: f0 },
                cur,
            ))
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_36(cur, child)?;
            let (f2, cur) = decode_type_36(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::PqAuthorityRegistered {
                    account: f0,
                    aura: f1,
                    grandpa: f2,
                },
                cur,
            ))
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_99(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::PqConsensusActivated {
                    aura_from_slot: f0,
                    grandpa_from_set_id: f1,
                    grandpa_change_delay: f2,
                },
                cur,
            ))
        }
        27 => {
            let _ = depth;
            Ok((crate::types::AdminUtilsEvent::PqConsensusActivationCancelled, rest))
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_99(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            let (f3, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::PqConsensusForceActivated {
                    aura_from_slot: f0,
                    grandpa_from_set_id: f1,
                    grandpa_change_delay: f2,
                    median_last_finalized: f3,
                },
                cur,
            ))
        }
        29 => {
            let _ = depth;
            Ok((crate::types::AdminUtilsEvent::PqAuthorityRegistrationsCleared, rest))
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_36(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::PqAuthorityRemoved { aura: f0 }, cur))
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_80(cur, child)?;
            let (f2, cur) = decode_type_2(cur, child)?;
            Ok((
                crate::types::AdminUtilsEvent::CommitBurnConfigSet {
                    netuid: f0,
                    mecid: f1,
                    channel: f2,
                },
                cur,
            ))
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowDecayRateSet { blocks: f0 }, cur))
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowMaturityRateSet { value: f0 }, cur))
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowCoverCapBpsSet { value: f0 }, cur))
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowShortMinHoldSet { value: f0 }, cur))
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowPendingCoverBpsSet { value: f0 }, cur))
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowBurnBonusBpsSet { value: f0 }, cur))
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_59(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowGateTemperatureSet { value: f0 }, cur))
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_59(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowPriceMaturityLambdaSet { value: f0 }, cur))
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::PriceGateEnabledSet { enabled: f0 }, cur))
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowLockBonusBpsSet { value: f0 }, cur))
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::AdminUtilsEvent::FlowPriceLiquidityKSet { value: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_97<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PrecompileEnum, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::PrecompileEnum::BalanceTransfer, rest)),
        1 => Ok((crate::types::PrecompileEnum::Staking, rest)),
        2 => Ok((crate::types::PrecompileEnum::Subnet, rest)),
        3 => Ok((crate::types::PrecompileEnum::Metagraph, rest)),
        4 => Ok((crate::types::PrecompileEnum::Neuron, rest)),
        5 => Ok((crate::types::PrecompileEnum::UidLookup, rest)),
        6 => Ok((crate::types::PrecompileEnum::Alpha, rest)),
        7 => Ok((crate::types::PrecompileEnum::Crowdloan, rest)),
        8 => Ok((crate::types::PrecompileEnum::Proxy, rest)),
        9 => Ok((crate::types::PrecompileEnum::Leasing, rest)),
        10 => Ok((crate::types::PrecompileEnum::AddressMapping, rest)),
        11 => Ok((crate::types::PrecompileEnum::VotingPower, rest)),
        12 => Ok((crate::types::PrecompileEnum::AccountBalance, rest)),
        13 => Ok((crate::types::PrecompileEnum::Scheduler, rest)),
        14 => Ok((crate::types::PrecompileEnum::Drand, rest)),
        15 => Ok((crate::types::PrecompileEnum::Timestamp, rest)),
        16 => Ok((crate::types::PrecompileEnum::RuntimeConfiguration, rest)),
        17 => Ok((crate::types::PrecompileEnum::PrecompileRegistry, rest)),
        18 => Ok((crate::types::PrecompileEnum::Gamma, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_98<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketTradePriceReference, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::BasketTradePriceReference::SpotOnly, rest)),
        1 => Ok((crate::types::BasketTradePriceReference::StrictestEmaAndSpot, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_99<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Slot, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::Slot(f0), cur))
}

pub(crate) fn decode_type_100<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SafeModeEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SafeModeEvent::Entered { until: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::SafeModeEvent::Extended { until: f0 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_101(cur, child)?;
            Ok((crate::types::SafeModeEvent::Exited { reason: f0 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SafeModeEvent::DepositPlaced { account: f0, amount: f1 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SafeModeEvent::DepositReleased { account: f0, amount: f1 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::SafeModeEvent::DepositSlashed { account: f0, amount: f1 }, cur))
        }
        6 => {
            let _ = depth;
            Ok((crate::types::SafeModeEvent::CannotDeposit, rest))
        }
        7 => {
            let _ = depth;
            Ok((crate::types::SafeModeEvent::CannotRelease, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_101<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SafeModeExitReason, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SafeModeExitReason::Timeout, rest)),
        1 => Ok((crate::types::SafeModeExitReason::Force, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_102<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EthereumEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            let (f1, cur) = decode_type_55(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            let (f3, cur) = decode_type_103(cur, child)?;
            let (f4, cur) = decode_type_15(cur, child)?;
            Ok((
                crate::types::EthereumEvent::Executed {
                    from: f0,
                    to: f1,
                    transaction_hash: f2,
                    exit_reason: f3,
                    extra_data: f4,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_103<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EvmCoreExitReason<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_104(cur, child)?;
            Ok((crate::types::EvmCoreExitReason::Succeed(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_105(cur, child)?;
            Ok((crate::types::EvmCoreExitReason::Error(f0), cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_109(cur, child)?;
            Ok((crate::types::EvmCoreExitReason::Revert(f0), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_110(cur, child)?;
            Ok((crate::types::EvmCoreExitReason::Fatal(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_104<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExitSucceed, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ExitSucceed::Stopped, rest)),
        1 => Ok((crate::types::ExitSucceed::Returned, rest)),
        2 => Ok((crate::types::ExitSucceed::Suicided, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_105<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExitError<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::ExitError::StackUnderflow, rest))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::ExitError::StackOverflow, rest))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::ExitError::InvalidJump, rest))
        }
        3 => {
            let _ = depth;
            Ok((crate::types::ExitError::InvalidRange, rest))
        }
        4 => {
            let _ = depth;
            Ok((crate::types::ExitError::DesignatedInvalid, rest))
        }
        5 => {
            let _ = depth;
            Ok((crate::types::ExitError::CallTooDeep, rest))
        }
        6 => {
            let _ = depth;
            Ok((crate::types::ExitError::CreateCollision, rest))
        }
        7 => {
            let _ = depth;
            Ok((crate::types::ExitError::CreateContractLimit, rest))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_106(cur, child)?;
            Ok((crate::types::ExitError::InvalidCode(f0), cur))
        }
        8 => {
            let _ = depth;
            Ok((crate::types::ExitError::OutOfOffset, rest))
        }
        9 => {
            let _ = depth;
            Ok((crate::types::ExitError::OutOfGas, rest))
        }
        10 => {
            let _ = depth;
            Ok((crate::types::ExitError::OutOfFund, rest))
        }
        11 => {
            let _ = depth;
            Ok((crate::types::ExitError::PcUnderflow, rest))
        }
        12 => {
            let _ = depth;
            Ok((crate::types::ExitError::CreateEmpty, rest))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_107(cur, child)?;
            Ok((crate::types::ExitError::Other(f0), cur))
        }
        14 => {
            let _ = depth;
            Ok((crate::types::ExitError::MaxNonce, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_106<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Opcode, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    Ok((crate::types::Opcode(f0), cur))
}

pub(crate) fn decode_type_107<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a str, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_108(input, child)
}

pub(crate) fn decode_type_108<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a str, &'a [u8]), DecodeError> {
    let _ = depth;
    crate::codec::decode_str(input)
}

pub(crate) fn decode_type_109<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExitRevert, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ExitRevert::Reverted, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_110<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExitFatal<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::ExitFatal::NotSupported, rest))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::ExitFatal::UnhandledInterrupt, rest))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_105(cur, child)?;
            Ok((crate::types::ExitFatal::CallErrorAsFatal(f0), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_107(cur, child)?;
            Ok((crate::types::ExitFatal::Other(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_111<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EvmEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_112(cur, child)?;
            Ok((crate::types::EvmEvent::Log { log: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            Ok((crate::types::EvmEvent::Created { address: f0 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            Ok((crate::types::EvmEvent::CreatedFailed { address: f0 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            Ok((crate::types::EvmEvent::Executed { address: f0 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            Ok((crate::types::EvmEvent::ExecutedFailed { address: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_112<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Log<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_55(cur, child)?;
    let (f1, cur) = decode_type_52(cur, child)?;
    let (f2, cur) = decode_type_15(cur, child)?;
    Ok((crate::types::Log { address: f0, topics: f1, data: f2 }, cur))
}

pub(crate) fn decode_type_113<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BaseFeeEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_114(cur, child)?;
            Ok((crate::types::BaseFeeEvent::NewBaseFeePerGas { fee: f0 }, cur))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::BaseFeeEvent::BaseFeeOverflow, rest))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_116(cur, child)?;
            Ok((crate::types::BaseFeeEvent::NewElasticity { elasticity: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_114<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::U256, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (bytes, rest) = crate::codec::take_chunk::<32>(input)?;
    Ok((crate::types::U256(bytes), rest))
}

pub(crate) fn decode_type_116<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Permill, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::Permill(f0), cur))
}

pub(crate) fn decode_type_117<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DrandEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::DrandEvent::BeaconConfigChanged, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_74(cur, child)?;
            Ok((crate::types::DrandEvent::NewPulse { rounds: f0 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::DrandEvent::SetOldestStoredRound(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_118<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CrowdloanEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_4(cur, child)?;
            let (f3, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::CrowdloanEvent::Created {
                    crowdloan_id: f0,
                    creator: f1,
                    end: f2,
                    cap: f3,
                },
                cur,
            ))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::CrowdloanEvent::Contributed {
                    crowdloan_id: f0,
                    contributor: f1,
                    amount: f2,
                },
                cur,
            ))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::CrowdloanEvent::Withdrew {
                    crowdloan_id: f0,
                    contributor: f1,
                    amount: f2,
                },
                cur,
            ))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::CrowdloanEvent::PartiallyRefunded { crowdloan_id: f0 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::CrowdloanEvent::AllRefunded { crowdloan_id: f0 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::CrowdloanEvent::Finalized { crowdloan_id: f0 }, cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::CrowdloanEvent::Dissolved { crowdloan_id: f0 }, cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::CrowdloanEvent::MinContributionUpdated {
                    crowdloan_id: f0,
                    new_min_contribution: f1,
                },
                cur,
            ))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::CrowdloanEvent::EndUpdated { crowdloan_id: f0, new_end: f1 }, cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::CrowdloanEvent::CapUpdated { crowdloan_id: f0, new_cap: f1 }, cur))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_119(cur, child)?;
            Ok((
                crate::types::CrowdloanEvent::MaxContributionUpdated {
                    crowdloan_id: f0,
                    new_max_contribution: f1,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_119<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::TaoBalance>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_6(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_120<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorSwapEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorSwapEvent::FeeRateSet { netuid: f0, rate: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::SubtensorSwapEvent::DefaultFeeRateSet { rate: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_121<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractsEvent<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::ContractsEvent::Instantiated { deployer: f0, contract: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::ContractsEvent::Terminated { contract: f0, beneficiary: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::ContractsEvent::CodeStored {
                    code_hash: f0,
                    deposit_held: f1,
                    uploader: f2,
                },
                cur,
            ))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            Ok((crate::types::ContractsEvent::ContractEmitted { contract: f0, data: f1 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_6(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::ContractsEvent::CodeRemoved {
                    code_hash: f0,
                    deposit_released: f1,
                    remover: f2,
                },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_14(cur, child)?;
            let (f2, cur) = decode_type_14(cur, child)?;
            Ok((
                crate::types::ContractsEvent::ContractCodeUpdated {
                    contract: f0,
                    new_code_hash: f1,
                    old_code_hash: f2,
                },
                cur,
            ))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_122(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::ContractsEvent::Called { caller: f0, contract: f1 }, cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::ContractsEvent::DelegateCalled { contract: f0, code_hash: f1 }, cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::ContractsEvent::StorageDepositTransferredAndHeld {
                    from: f0,
                    to: f1,
                    amount: f2,
                },
                cur,
            ))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::ContractsEvent::StorageDepositTransferredAndReleased {
                    from: f0,
                    to: f1,
                    amount: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_122<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Origin, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::Origin::Root, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::Origin::Signed(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_124<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ShieldEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::ShieldEvent::EncryptedSubmitted { id: f0, who: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicStored { index: f0, who: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicDecodeFailed { index: f0 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_27(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicDispatchFailed { index: f0, error: f1 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicDispatched { index: f0 }, cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicExpired { index: f0 }, cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicPostponed { index: f0 }, cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::MaxPendingExtrinsicsNumberSet { value: f0 }, cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::ShieldEvent::OnInitializeWeightSet { value: f0 }, cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicLifetimeSet { value: f0 }, cur))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::ShieldEvent::MaxExtrinsicWeightSet { value: f0 }, cur))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::ShieldEvent::ExtrinsicWeightExceeded { index: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_125<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LimitOrdersEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            let (f3, cur) = decode_type_126(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::OrderExecuted {
                    order_id: f0,
                    signer: f1,
                    netuid: f2,
                    order_type: f3,
                    amount_in: f4,
                    amount_out: f5,
                },
                cur,
            ))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_27(cur, child)?;
            Ok((crate::types::LimitOrdersEvent::OrderSkipped { order_id: f0, reason: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::LimitOrdersEvent::OrderCancelled { order_id: f0, signer: f1 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_127(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::GroupExecutionSummary {
                    netuid: f0,
                    net_side: f1,
                    net_amount: f2,
                    actual_out: f3,
                    executed_count: f4,
                },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::LimitOrdersPalletStatusChanged { enabled: f0 },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_128(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::LinkedOutputRecorded {
                    order_id: f0,
                    signer: f1,
                    asset: f2,
                    total: f3,
                    expires_at: f4,
                },
                cur,
            ))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_14(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::LinkedOutputConsumed {
                    provider: f0,
                    consumer: f1,
                    amount: f2,
                    undrawn: f3,
                },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::LinkedOutputPruned { order_id: f0, total: f1 },
                cur,
            ))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LimitOrdersEvent::OrderApproved {
                    order_id: f0,
                    signer: f1,
                    nonce: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_126<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OrderType, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::OrderType::LimitBuy, rest)),
        1 => Ok((crate::types::OrderType::TakeProfit, rest)),
        2 => Ok((crate::types::OrderType::StopLoss, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_127<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OrderSide, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::OrderSide::Buy, rest)),
        1 => Ok((crate::types::OrderSide::Sell, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_128<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LinkedAsset, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::LinkedAsset::Tao, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_42(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::LinkedAsset::Alpha { netuid: f0, hotkey: f1 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_129<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::HashedAccountsEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::HashedAccountsEvent::Registered {
                    account: f0,
                    sponsor: f1,
                    deposit: f2,
                },
                cur,
            ))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::HashedAccountsEvent::RegisteredMlDsa {
                    account: f0,
                    sponsor: f1,
                    deposit: f2,
                },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_6(cur, child)?;
            Ok((
                crate::types::HashedAccountsEvent::DerivedProtected {
                    account: f0,
                    sponsor: f1,
                    deposit: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_130<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PqKeysEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_131(cur, child)?;
            Ok((crate::types::PqKeysEvent::PqKeyBound { account: f0, scheme: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_131(cur, child)?;
            Ok((
                crate::types::PqKeysEvent::PqH160Bound { address: f0, account: f1, scheme: f2 },
                cur,
            ))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::PqKeysEvent::EcFreezeChanged { frozen: f0 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_132(cur, child)?;
            Ok((crate::types::PqKeysEvent::PqCommitmentBound { account: f0, commitment: f1 }, cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_132(cur, child)?;
            Ok((
                crate::types::PqKeysEvent::PqH160CommitmentBound {
                    address: f0,
                    account: f1,
                    commitment: f2,
                },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_131(cur, child)?;
            Ok((crate::types::PqKeysEvent::PqKeyRevealed { account: f0, scheme: f1 }, cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_131(cur, child)?;
            Ok((
                crate::types::PqKeysEvent::PqH160KeyRevealed {
                    address: f0,
                    account: f1,
                    scheme: f2,
                },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_131(cur, child)?;
            Ok((crate::types::PqKeysEvent::PqKeyRecovered { account: f0, scheme: f1 }, cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_131(cur, child)?;
            Ok((
                crate::types::PqKeysEvent::PqH160Recovered { address: f0, account: f1, scheme: f2 },
                cur,
            ))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_134(cur, child)?;
            let (f2, cur) = decode_type_1(cur, child)?;
            Ok((
                crate::types::PqKeysEvent::AccountMigrated {
                    account: f0,
                    scheme: f1,
                    initial_commitment: f2,
                },
                cur,
            ))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_134(cur, child)?;
            let (f3, cur) = decode_type_1(cur, child)?;
            Ok((
                crate::types::PqKeysEvent::H160Migrated {
                    address: f0,
                    account: f1,
                    scheme: f2,
                    initial_commitment: f3,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_131<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PqScheme, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::PqScheme::MlDsa65, rest)),
        1 => Ok((crate::types::PqScheme::SlhDsaShake128S, rest)),
        2 => Ok((crate::types::PqScheme::MlDsa44, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_132<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::KeyCommitment, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_133(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    Ok((crate::types::KeyCommitment { alg: f0, hash: f1 }, cur))
}

pub(crate) fn decode_type_133<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::KeyAlg, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::KeyAlg::P384Rolling, rest)),
        1 => Ok((crate::types::KeyAlg::MlDsa65, rest)),
        2 => Ok((crate::types::KeyAlg::SlhDsaShake128S, rest)),
        3 => Ok((crate::types::KeyAlg::MlDsa44, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_134<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Scheme, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        1 => Ok((crate::types::Scheme::Sr25519, rest)),
        3 => Ok((crate::types::Scheme::Ed25519, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_135<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LendingEvent, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::LendingEvent::IsShortingEnabledSet { enabled: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_136(cur, child)?;
            let (f1, cur) = decode_type_136(cur, child)?;
            Ok((crate::types::LendingEvent::ShortParamsSet { old: f0, new: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_137(cur, child)?;
            let (f1, cur) = decode_type_137(cur, child)?;
            Ok((crate::types::LendingEvent::LendingParamsSet { old: f0, new: f1 }, cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::PositionOpened {
                    who: f0,
                    netuid: f1,
                    q: f2,
                    proceeds: f3,
                    collateral: f4,
                },
                cur,
            ))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::PositionClosed {
                    who: f0,
                    netuid: f1,
                    alpha: f2,
                    cost: f3,
                    refund: f4,
                },
                cur,
            ))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::LendingEvent::InterestCharged {
                    who: f0,
                    netuid: f1,
                    tao: f2,
                    rate_bps: f3,
                },
                cur,
            ))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            let (f6, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortDefaulted {
                    who: f0,
                    netuid: f1,
                    alpha_bought: f2,
                    tao_spent: f3,
                    tao_to_pool: f4,
                    residual_alpha: f5,
                    residual_burned: f6,
                },
                cur,
            ))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortExpired {
                    who: f0,
                    netuid: f1,
                    alpha_bought: f2,
                    tao_spent: f3,
                    refund: f4,
                },
                cur,
            ))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::LendingEvent::ShortOverdue { who: f0, netuid: f1 }, cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_59(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortSettledOnDissolution {
                    who: f0,
                    netuid: f1,
                    price: f2,
                    paid: f3,
                    refund: f4,
                },
                cur,
            ))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_0(cur, child)?;
            let (f2, cur) = decode_type_42(cur, child)?;
            Ok((crate::types::LendingEvent::PositionRekeyed { old: f0, new: f1, netuid: f2 }, cur))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::LendingEvent::IsLongingEnabledSet { enabled: f0 }, cur))
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::LendingEvent::IsBuyLongingEnabledSet { enabled: f0 }, cur))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::BuyLongOpened {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    collateral_locked: f4,
                    alpha_bought: f5,
                },
                cur,
            ))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::BuyLongClosed {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    alpha_sold: f3,
                    collateral_returned: f4,
                    interest_burned: f5,
                },
                cur,
            ))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            let (f6, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::BuyLongDefaulted {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    alpha_kept: f4,
                    alpha_refunded: f5,
                    tao_burned: f6,
                },
                cur,
            ))
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            let (f6, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::BuyLongExpired {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    alpha_kept: f4,
                    alpha_refunded: f5,
                    tao_burned: f6,
                },
                cur,
            ))
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_138(cur, child)?;
            let (f1, cur) = decode_type_138(cur, child)?;
            Ok((crate::types::LendingEvent::LongParamsSet { old: f0, new: f1 }, cur))
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_139(cur, child)?;
            Ok((crate::types::LendingEvent::ShortFundingSet { kind: f0 }, cur))
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortYieldPerRootProportionSet { old: f0, new: f1 },
                cur,
            ))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongYieldPerRootProportionSet { old: f0, new: f1 },
                cur,
            ))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortLifted {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                },
                cur,
            ))
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortLiftReturned {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    alpha_returned: f3,
                },
                cur,
            ))
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_0(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::CollateralReturnedToOwnerHotkey {
                    who: f0,
                    netuid: f1,
                    hotkey: f2,
                    owner_hotkey: f3,
                    alpha: f4,
                },
                cur,
            ))
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            Ok((
                crate::types::LendingEvent::CollateralReturnRefused {
                    who: f0,
                    netuid: f1,
                    hotkey: f2,
                },
                cur,
            ))
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongOpened {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    collateral: f4,
                },
                cur,
            ))
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongClosed {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    interest_burned: f4,
                    collateral_returned: f5,
                },
                cur,
            ))
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongInterestCharged {
                    who: f0,
                    netuid: f1,
                    burned: f2,
                    alpha_sold: f3,
                    rate_bps: f4,
                },
                cur,
            ))
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            let (f6, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongDefaulted {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    alpha_kept: f4,
                    alpha_refunded: f5,
                    tao_burned: f6,
                },
                cur,
            ))
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            let (f5, cur) = decode_type_7(cur, child)?;
            let (f6, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongExpired {
                    who: f0,
                    netuid: f1,
                    lifted_tao: f2,
                    lifted_alpha: f3,
                    alpha_kept: f4,
                    alpha_refunded: f5,
                    tao_burned: f6,
                },
                cur,
            ))
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_59(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            let (f4, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::LongSettledOnDissolution {
                    who: f0,
                    netuid: f1,
                    price: f2,
                    paid: f3,
                    refund: f4,
                },
                cur,
            ))
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortSqueezeBurned { who: f0, netuid: f1, tao: f2 },
                cur,
            ))
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortRootCollateralLocked {
                    who: f0,
                    netuid: f1,
                    hotkey: f2,
                    locked: f3,
                },
                cur,
            ))
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortRootCollateralDrawn {
                    who: f0,
                    netuid: f1,
                    hotkey: f2,
                    drawn: f3,
                },
                cur,
            ))
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_42(cur, child)?;
            let (f2, cur) = decode_type_0(cur, child)?;
            let (f3, cur) = decode_type_7(cur, child)?;
            Ok((
                crate::types::LendingEvent::ShortRootCollateralReleased {
                    who: f0,
                    netuid: f1,
                    hotkey: f2,
                    released: f3,
                },
                cur,
            ))
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::LendingEvent::MaxPositionsPerHolderSet { limit: f0 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_136<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ShortParams, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::ShortParams {
            cover_bps: f0,
            max_short_share_bps: f1,
            max_short_duration_blocks: f2,
        },
        cur,
    ))
}

pub(crate) fn decode_type_137<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LendingParams, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::LendingParams {
            min_notional: f0,
            apr_bps: f1,
            yield_margin_bps: f2,
            rate_cap_bps: f3,
            charge_interval_blocks: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_138<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongParams, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::LongParams {
            dump_cover_bps: f0,
            max_long_share_bps: f1,
            max_long_duration_blocks: f2,
            apr_bps: f3,
            rate_cap_bps: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_139<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ShortKind, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ShortKind::Lift, rest)),
        1 => Ok((crate::types::ShortKind::Mint, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_140<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Phase, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::Phase::ApplyExtrinsic(f0), cur))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::Phase::Finalization, rest))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::Phase::Initialization, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_141<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u32, u32)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_89), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_89(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_89), tail))
}

pub(crate) fn decode_type_142<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LastRuntimeUpgradeInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_143(cur, child)?;
    let (f1, cur) = decode_type_107(cur, child)?;
    Ok((crate::types::LastRuntimeUpgradeInfo { spec_version: f0, spec_name: f1 }, cur))
}

pub(crate) fn decode_type_143<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u32, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u32, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((raw, rest))
}

pub(crate) fn decode_type_144<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CodeUpgradeAuthorization, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_14(cur, child)?;
    let (f1, cur) = decode_type_10(cur, child)?;
    Ok((crate::types::CodeUpgradeAuthorization { code_hash: f0, check_version: f1 }, cur))
}

pub(crate) fn decode_type_148<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, &'a [u8]>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_15), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_15(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_15), tail))
}

pub(crate) fn decode_type_149<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BlockWeights, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_12(cur, child)?;
    let (f2, cur) = decode_type_150(cur, child)?;
    Ok((crate::types::BlockWeights { base_block: f0, max_block: f1, per_class: f2 }, cur))
}

pub(crate) fn decode_type_150<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PerDispatchClassWeightsPerClass, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_151(cur, child)?;
    let (f1, cur) = decode_type_151(cur, child)?;
    let (f2, cur) = decode_type_151(cur, child)?;
    Ok((
        crate::types::PerDispatchClassWeightsPerClass {
            normal: f0,
            operational: f1,
            mandatory: f2,
        },
        cur,
    ))
}

pub(crate) fn decode_type_151<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::WeightsPerClass, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_152(cur, child)?;
    let (f2, cur) = decode_type_152(cur, child)?;
    let (f3, cur) = decode_type_152(cur, child)?;
    Ok((
        crate::types::WeightsPerClass {
            base_extrinsic: f0,
            max_extrinsic: f1,
            max_total: f2,
            reserved: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_152<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::Weight>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_12(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_153<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BlockLength, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_154(cur, child)?;
    Ok((crate::types::BlockLength { max: f0 }, cur))
}

pub(crate) fn decode_type_154<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PerDispatchClassU32, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::PerDispatchClassU32 { normal: f0, operational: f1, mandatory: f2 }, cur))
}

pub(crate) fn decode_type_155<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RuntimeDbWeight, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::RuntimeDbWeight { read: f0, write: f1 }, cur))
}

pub(crate) fn decode_type_156<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RuntimeVersion<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_107(cur, child)?;
    let (f1, cur) = decode_type_107(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    let (f5, cur) = decode_type_157(cur, child)?;
    let (f6, cur) = decode_type_4(cur, child)?;
    let (f7, cur) = decode_type_2(cur, child)?;
    Ok((
        crate::types::RuntimeVersion {
            spec_name: f0,
            impl_name: f1,
            authoring_version: f2,
            spec_version: f3,
            impl_version: f4,
            apis: f5,
            transaction_version: f6,
            system_version: f7,
        },
        cur,
    ))
}

pub(crate) fn decode_type_157<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, ([u8; 8], u32)>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_158(input, child)
}

pub(crate) fn decode_type_158<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, ([u8; 8], u32)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_159), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_159(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_159), tail))
}

pub(crate) fn decode_type_159<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(([u8; 8], u32), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_160(cur, child)?;
    let (e1, cur) = decode_type_4(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_160<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<8>(input)
}

pub(crate) fn decode_type_161<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SystemError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SystemError::InvalidSpecName, rest)),
        1 => Ok((crate::types::SystemError::SpecVersionNeedsToIncrease, rest)),
        2 => Ok((crate::types::SystemError::FailedToExtractRuntimeVersion, rest)),
        3 => Ok((crate::types::SystemError::NonDefaultComposite, rest)),
        4 => Ok((crate::types::SystemError::NonZeroRefCount, rest)),
        5 => Ok((crate::types::SystemError::CallFiltered, rest)),
        6 => Ok((crate::types::SystemError::MultiBlockMigrationsOngoing, rest)),
        7 => Ok((crate::types::SystemError::NothingAuthorized, rest)),
        8 => Ok((crate::types::SystemError::Unauthorized, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_171<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 64], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<64>(input)
}

pub(crate) fn decode_type_182<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TaoBalance, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u64, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((crate::types::TaoBalance(raw), rest))
}

pub(crate) fn decode_type_183<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AccountId32>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_0), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_0(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_0), tail))
}

pub(crate) fn decode_type_186<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u16>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_43), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_43(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_43), tail))
}

pub(crate) fn decode_type_188<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u16, u16)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_189), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_189(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_189), tail))
}

pub(crate) fn decode_type_189<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u16, u16), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_190(cur, child)?;
    let (e1, cur) = decode_type_190(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_190<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u16, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u16, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((raw, rest))
}

pub(crate) fn decode_type_191<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u64>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_13), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_13(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_13), tail))
}

pub(crate) fn decode_type_192<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_194<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::NetUid>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_42(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_195<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 65], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<65>(input)
}

pub(crate) fn decode_type_196<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Percent, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    Ok((crate::types::Percent(f0), cur))
}

pub(crate) fn decode_type_198<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::NetUid>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_42), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_42(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_42), tail))
}

pub(crate) fn decode_type_202<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u64>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_7(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_205<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OriginCaller, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_206(cur, child)?;
            Ok((crate::types::OriginCaller::System(f0), cur))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_207(cur, child)?;
            Ok((crate::types::OriginCaller::Ethereum(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_206<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DispatchRawOrigin, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::DispatchRawOrigin::Root, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            Ok((crate::types::DispatchRawOrigin::Signed(f0), cur))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::DispatchRawOrigin::None, rest))
        }
        3 => {
            let _ = depth;
            Ok((crate::types::DispatchRawOrigin::Authorized, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_207<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EthereumRawOrigin, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            Ok((crate::types::EthereumRawOrigin::EthereumTransaction(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_213<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<(u32, u32)>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_89(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_217<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CommitmentInfoView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_218(cur, child)?;
    Ok((crate::types::CommitmentInfoView { fields: f0 }, cur))
}

pub(crate) fn decode_type_218<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::Data<'a>>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_345(input, child)
}

pub(crate) fn decode_type_219<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Data<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::Data::None, rest))
        }
        1 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok((crate::types::Data::Raw0, rest))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_221(cur, child)?;
            Ok((crate::types::Data::Raw1(f0), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_222(cur, child)?;
            Ok((crate::types::Data::Raw2(f0), cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_223(cur, child)?;
            Ok((crate::types::Data::Raw3(f0), cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_19(cur, child)?;
            Ok((crate::types::Data::Raw4(f0), cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_224(cur, child)?;
            Ok((crate::types::Data::Raw5(f0), cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_225(cur, child)?;
            Ok((crate::types::Data::Raw6(f0), cur))
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_226(cur, child)?;
            Ok((crate::types::Data::Raw7(f0), cur))
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_160(cur, child)?;
            Ok((crate::types::Data::Raw8(f0), cur))
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_227(cur, child)?;
            Ok((crate::types::Data::Raw9(f0), cur))
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_228(cur, child)?;
            Ok((crate::types::Data::Raw10(f0), cur))
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_229(cur, child)?;
            Ok((crate::types::Data::Raw11(f0), cur))
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_230(cur, child)?;
            Ok((crate::types::Data::Raw12(f0), cur))
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_231(cur, child)?;
            Ok((crate::types::Data::Raw13(f0), cur))
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_232(cur, child)?;
            Ok((crate::types::Data::Raw14(f0), cur))
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_233(cur, child)?;
            Ok((crate::types::Data::Raw15(f0), cur))
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_234(cur, child)?;
            Ok((crate::types::Data::Raw16(f0), cur))
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_235(cur, child)?;
            Ok((crate::types::Data::Raw17(f0), cur))
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_236(cur, child)?;
            Ok((crate::types::Data::Raw18(f0), cur))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_237(cur, child)?;
            Ok((crate::types::Data::Raw19(f0), cur))
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_56(cur, child)?;
            Ok((crate::types::Data::Raw20(f0), cur))
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_238(cur, child)?;
            Ok((crate::types::Data::Raw21(f0), cur))
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_239(cur, child)?;
            Ok((crate::types::Data::Raw22(f0), cur))
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_240(cur, child)?;
            Ok((crate::types::Data::Raw23(f0), cur))
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_241(cur, child)?;
            Ok((crate::types::Data::Raw24(f0), cur))
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_242(cur, child)?;
            Ok((crate::types::Data::Raw25(f0), cur))
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_243(cur, child)?;
            Ok((crate::types::Data::Raw26(f0), cur))
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_244(cur, child)?;
            Ok((crate::types::Data::Raw27(f0), cur))
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_245(cur, child)?;
            Ok((crate::types::Data::Raw28(f0), cur))
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_246(cur, child)?;
            Ok((crate::types::Data::Raw29(f0), cur))
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_247(cur, child)?;
            Ok((crate::types::Data::Raw30(f0), cur))
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_248(cur, child)?;
            Ok((crate::types::Data::Raw31(f0), cur))
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_1(cur, child)?;
            Ok((crate::types::Data::Raw32(f0), cur))
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_249(cur, child)?;
            Ok((crate::types::Data::Raw33(f0), cur))
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_250(cur, child)?;
            Ok((crate::types::Data::Raw34(f0), cur))
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_251(cur, child)?;
            Ok((crate::types::Data::Raw35(f0), cur))
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_252(cur, child)?;
            Ok((crate::types::Data::Raw36(f0), cur))
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_253(cur, child)?;
            Ok((crate::types::Data::Raw37(f0), cur))
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_254(cur, child)?;
            Ok((crate::types::Data::Raw38(f0), cur))
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_255(cur, child)?;
            Ok((crate::types::Data::Raw39(f0), cur))
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_256(cur, child)?;
            Ok((crate::types::Data::Raw40(f0), cur))
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_257(cur, child)?;
            Ok((crate::types::Data::Raw41(f0), cur))
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_258(cur, child)?;
            Ok((crate::types::Data::Raw42(f0), cur))
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_259(cur, child)?;
            Ok((crate::types::Data::Raw43(f0), cur))
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_260(cur, child)?;
            Ok((crate::types::Data::Raw44(f0), cur))
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_261(cur, child)?;
            Ok((crate::types::Data::Raw45(f0), cur))
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_262(cur, child)?;
            Ok((crate::types::Data::Raw46(f0), cur))
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_263(cur, child)?;
            Ok((crate::types::Data::Raw47(f0), cur))
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_264(cur, child)?;
            Ok((crate::types::Data::Raw48(f0), cur))
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_265(cur, child)?;
            Ok((crate::types::Data::Raw49(f0), cur))
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_266(cur, child)?;
            Ok((crate::types::Data::Raw50(f0), cur))
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_267(cur, child)?;
            Ok((crate::types::Data::Raw51(f0), cur))
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_268(cur, child)?;
            Ok((crate::types::Data::Raw52(f0), cur))
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_269(cur, child)?;
            Ok((crate::types::Data::Raw53(f0), cur))
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_270(cur, child)?;
            Ok((crate::types::Data::Raw54(f0), cur))
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_271(cur, child)?;
            Ok((crate::types::Data::Raw55(f0), cur))
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_272(cur, child)?;
            Ok((crate::types::Data::Raw56(f0), cur))
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_273(cur, child)?;
            Ok((crate::types::Data::Raw57(f0), cur))
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_274(cur, child)?;
            Ok((crate::types::Data::Raw58(f0), cur))
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_275(cur, child)?;
            Ok((crate::types::Data::Raw59(f0), cur))
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_276(cur, child)?;
            Ok((crate::types::Data::Raw60(f0), cur))
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_277(cur, child)?;
            Ok((crate::types::Data::Raw61(f0), cur))
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_278(cur, child)?;
            Ok((crate::types::Data::Raw62(f0), cur))
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_279(cur, child)?;
            Ok((crate::types::Data::Raw63(f0), cur))
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_171(cur, child)?;
            Ok((crate::types::Data::Raw64(f0), cur))
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_195(cur, child)?;
            Ok((crate::types::Data::Raw65(f0), cur))
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_280(cur, child)?;
            Ok((crate::types::Data::Raw66(f0), cur))
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_281(cur, child)?;
            Ok((crate::types::Data::Raw67(f0), cur))
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_282(cur, child)?;
            Ok((crate::types::Data::Raw68(f0), cur))
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_283(cur, child)?;
            Ok((crate::types::Data::Raw69(f0), cur))
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_284(cur, child)?;
            Ok((crate::types::Data::Raw70(f0), cur))
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_285(cur, child)?;
            Ok((crate::types::Data::Raw71(f0), cur))
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_286(cur, child)?;
            Ok((crate::types::Data::Raw72(f0), cur))
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_287(cur, child)?;
            Ok((crate::types::Data::Raw73(f0), cur))
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_288(cur, child)?;
            Ok((crate::types::Data::Raw74(f0), cur))
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_289(cur, child)?;
            Ok((crate::types::Data::Raw75(f0), cur))
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_290(cur, child)?;
            Ok((crate::types::Data::Raw76(f0), cur))
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_291(cur, child)?;
            Ok((crate::types::Data::Raw77(f0), cur))
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_292(cur, child)?;
            Ok((crate::types::Data::Raw78(f0), cur))
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_293(cur, child)?;
            Ok((crate::types::Data::Raw79(f0), cur))
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_294(cur, child)?;
            Ok((crate::types::Data::Raw80(f0), cur))
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_295(cur, child)?;
            Ok((crate::types::Data::Raw81(f0), cur))
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_296(cur, child)?;
            Ok((crate::types::Data::Raw82(f0), cur))
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_297(cur, child)?;
            Ok((crate::types::Data::Raw83(f0), cur))
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_298(cur, child)?;
            Ok((crate::types::Data::Raw84(f0), cur))
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_299(cur, child)?;
            Ok((crate::types::Data::Raw85(f0), cur))
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_300(cur, child)?;
            Ok((crate::types::Data::Raw86(f0), cur))
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_301(cur, child)?;
            Ok((crate::types::Data::Raw87(f0), cur))
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_302(cur, child)?;
            Ok((crate::types::Data::Raw88(f0), cur))
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_303(cur, child)?;
            Ok((crate::types::Data::Raw89(f0), cur))
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_304(cur, child)?;
            Ok((crate::types::Data::Raw90(f0), cur))
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_305(cur, child)?;
            Ok((crate::types::Data::Raw91(f0), cur))
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_306(cur, child)?;
            Ok((crate::types::Data::Raw92(f0), cur))
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_307(cur, child)?;
            Ok((crate::types::Data::Raw93(f0), cur))
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_308(cur, child)?;
            Ok((crate::types::Data::Raw94(f0), cur))
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_309(cur, child)?;
            Ok((crate::types::Data::Raw95(f0), cur))
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_310(cur, child)?;
            Ok((crate::types::Data::Raw96(f0), cur))
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_311(cur, child)?;
            Ok((crate::types::Data::Raw97(f0), cur))
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_312(cur, child)?;
            Ok((crate::types::Data::Raw98(f0), cur))
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_313(cur, child)?;
            Ok((crate::types::Data::Raw99(f0), cur))
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_314(cur, child)?;
            Ok((crate::types::Data::Raw100(f0), cur))
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_315(cur, child)?;
            Ok((crate::types::Data::Raw101(f0), cur))
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_316(cur, child)?;
            Ok((crate::types::Data::Raw102(f0), cur))
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_317(cur, child)?;
            Ok((crate::types::Data::Raw103(f0), cur))
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_318(cur, child)?;
            Ok((crate::types::Data::Raw104(f0), cur))
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_319(cur, child)?;
            Ok((crate::types::Data::Raw105(f0), cur))
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_320(cur, child)?;
            Ok((crate::types::Data::Raw106(f0), cur))
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_321(cur, child)?;
            Ok((crate::types::Data::Raw107(f0), cur))
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_322(cur, child)?;
            Ok((crate::types::Data::Raw108(f0), cur))
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_323(cur, child)?;
            Ok((crate::types::Data::Raw109(f0), cur))
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_324(cur, child)?;
            Ok((crate::types::Data::Raw110(f0), cur))
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_325(cur, child)?;
            Ok((crate::types::Data::Raw111(f0), cur))
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_326(cur, child)?;
            Ok((crate::types::Data::Raw112(f0), cur))
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_327(cur, child)?;
            Ok((crate::types::Data::Raw113(f0), cur))
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_328(cur, child)?;
            Ok((crate::types::Data::Raw114(f0), cur))
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_329(cur, child)?;
            Ok((crate::types::Data::Raw115(f0), cur))
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_330(cur, child)?;
            Ok((crate::types::Data::Raw116(f0), cur))
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_331(cur, child)?;
            Ok((crate::types::Data::Raw117(f0), cur))
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_332(cur, child)?;
            Ok((crate::types::Data::Raw118(f0), cur))
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_333(cur, child)?;
            Ok((crate::types::Data::Raw119(f0), cur))
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_334(cur, child)?;
            Ok((crate::types::Data::Raw120(f0), cur))
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_335(cur, child)?;
            Ok((crate::types::Data::Raw121(f0), cur))
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_336(cur, child)?;
            Ok((crate::types::Data::Raw122(f0), cur))
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_337(cur, child)?;
            Ok((crate::types::Data::Raw123(f0), cur))
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_338(cur, child)?;
            Ok((crate::types::Data::Raw124(f0), cur))
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_339(cur, child)?;
            Ok((crate::types::Data::Raw125(f0), cur))
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_340(cur, child)?;
            Ok((crate::types::Data::Raw126(f0), cur))
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_341(cur, child)?;
            Ok((crate::types::Data::Raw127(f0), cur))
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_342(cur, child)?;
            Ok((crate::types::Data::Raw128(f0), cur))
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_1(cur, child)?;
            Ok((crate::types::Data::BlakeTwo256(f0), cur))
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_1(cur, child)?;
            Ok((crate::types::Data::Sha256(f0), cur))
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_1(cur, child)?;
            Ok((crate::types::Data::Keccak256(f0), cur))
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_1(cur, child)?;
            Ok((crate::types::Data::ShaThree256(f0), cur))
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_343(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::Data::TimelockEncrypted { encrypted: f0, reveal_round: f1 }, cur))
        }
        135 => {
            let _ = depth;
            Ok((crate::types::Data::ResetBondsFlag, rest))
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_344(cur, child)?;
            Ok((crate::types::Data::BigRaw(f0), cur))
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_343(cur, child)?;
            let (f1, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::Data::TimelockRevealFailed { encrypted: f0, reveal_round: f1 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_221<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 1], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<1>(input)
}

pub(crate) fn decode_type_222<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 2], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<2>(input)
}

pub(crate) fn decode_type_223<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 3], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<3>(input)
}

pub(crate) fn decode_type_224<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 5], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<5>(input)
}

pub(crate) fn decode_type_225<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 6], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<6>(input)
}

pub(crate) fn decode_type_226<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 7], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<7>(input)
}

pub(crate) fn decode_type_227<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 9], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<9>(input)
}

pub(crate) fn decode_type_228<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 10], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<10>(input)
}

pub(crate) fn decode_type_229<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 11], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<11>(input)
}

pub(crate) fn decode_type_230<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 12], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<12>(input)
}

pub(crate) fn decode_type_231<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 13], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<13>(input)
}

pub(crate) fn decode_type_232<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 14], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<14>(input)
}

pub(crate) fn decode_type_233<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 15], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<15>(input)
}

pub(crate) fn decode_type_234<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 16], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<16>(input)
}

pub(crate) fn decode_type_235<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 17], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<17>(input)
}

pub(crate) fn decode_type_236<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 18], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<18>(input)
}

pub(crate) fn decode_type_237<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 19], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<19>(input)
}

pub(crate) fn decode_type_238<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 21], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<21>(input)
}

pub(crate) fn decode_type_239<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 22], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<22>(input)
}

pub(crate) fn decode_type_240<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 23], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<23>(input)
}

pub(crate) fn decode_type_241<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 24], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<24>(input)
}

pub(crate) fn decode_type_242<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 25], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<25>(input)
}

pub(crate) fn decode_type_243<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 26], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<26>(input)
}

pub(crate) fn decode_type_244<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 27], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<27>(input)
}

pub(crate) fn decode_type_245<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 28], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<28>(input)
}

pub(crate) fn decode_type_246<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 29], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<29>(input)
}

pub(crate) fn decode_type_247<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 30], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<30>(input)
}

pub(crate) fn decode_type_248<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 31], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<31>(input)
}

pub(crate) fn decode_type_249<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 33], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<33>(input)
}

pub(crate) fn decode_type_250<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 34], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<34>(input)
}

pub(crate) fn decode_type_251<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 35], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<35>(input)
}

pub(crate) fn decode_type_252<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 36], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<36>(input)
}

pub(crate) fn decode_type_253<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 37], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<37>(input)
}

pub(crate) fn decode_type_254<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 38], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<38>(input)
}

pub(crate) fn decode_type_255<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 39], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<39>(input)
}

pub(crate) fn decode_type_256<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 40], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<40>(input)
}

pub(crate) fn decode_type_257<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 41], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<41>(input)
}

pub(crate) fn decode_type_258<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 42], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<42>(input)
}

pub(crate) fn decode_type_259<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 43], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<43>(input)
}

pub(crate) fn decode_type_260<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 44], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<44>(input)
}

pub(crate) fn decode_type_261<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 45], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<45>(input)
}

pub(crate) fn decode_type_262<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 46], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<46>(input)
}

pub(crate) fn decode_type_263<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 47], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<47>(input)
}

pub(crate) fn decode_type_264<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 48], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<48>(input)
}

pub(crate) fn decode_type_265<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 49], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<49>(input)
}

pub(crate) fn decode_type_266<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 50], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<50>(input)
}

pub(crate) fn decode_type_267<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 51], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<51>(input)
}

pub(crate) fn decode_type_268<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 52], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<52>(input)
}

pub(crate) fn decode_type_269<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 53], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<53>(input)
}

pub(crate) fn decode_type_270<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 54], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<54>(input)
}

pub(crate) fn decode_type_271<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 55], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<55>(input)
}

pub(crate) fn decode_type_272<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 56], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<56>(input)
}

pub(crate) fn decode_type_273<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 57], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<57>(input)
}

pub(crate) fn decode_type_274<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 58], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<58>(input)
}

pub(crate) fn decode_type_275<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 59], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<59>(input)
}

pub(crate) fn decode_type_276<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 60], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<60>(input)
}

pub(crate) fn decode_type_277<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 61], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<61>(input)
}

pub(crate) fn decode_type_278<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 62], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<62>(input)
}

pub(crate) fn decode_type_279<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 63], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<63>(input)
}

pub(crate) fn decode_type_280<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 66], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<66>(input)
}

pub(crate) fn decode_type_281<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 67], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<67>(input)
}

pub(crate) fn decode_type_282<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 68], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<68>(input)
}

pub(crate) fn decode_type_283<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 69], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<69>(input)
}

pub(crate) fn decode_type_284<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 70], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<70>(input)
}

pub(crate) fn decode_type_285<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 71], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<71>(input)
}

pub(crate) fn decode_type_286<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 72], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<72>(input)
}

pub(crate) fn decode_type_287<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 73], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<73>(input)
}

pub(crate) fn decode_type_288<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 74], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<74>(input)
}

pub(crate) fn decode_type_289<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 75], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<75>(input)
}

pub(crate) fn decode_type_290<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 76], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<76>(input)
}

pub(crate) fn decode_type_291<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 77], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<77>(input)
}

pub(crate) fn decode_type_292<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 78], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<78>(input)
}

pub(crate) fn decode_type_293<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 79], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<79>(input)
}

pub(crate) fn decode_type_294<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 80], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<80>(input)
}

pub(crate) fn decode_type_295<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 81], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<81>(input)
}

pub(crate) fn decode_type_296<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 82], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<82>(input)
}

pub(crate) fn decode_type_297<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 83], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<83>(input)
}

pub(crate) fn decode_type_298<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 84], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<84>(input)
}

pub(crate) fn decode_type_299<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 85], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<85>(input)
}

pub(crate) fn decode_type_300<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 86], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<86>(input)
}

pub(crate) fn decode_type_301<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 87], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<87>(input)
}

pub(crate) fn decode_type_302<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 88], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<88>(input)
}

pub(crate) fn decode_type_303<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 89], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<89>(input)
}

pub(crate) fn decode_type_304<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 90], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<90>(input)
}

pub(crate) fn decode_type_305<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 91], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<91>(input)
}

pub(crate) fn decode_type_306<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 92], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<92>(input)
}

pub(crate) fn decode_type_307<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 93], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<93>(input)
}

pub(crate) fn decode_type_308<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 94], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<94>(input)
}

pub(crate) fn decode_type_309<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 95], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<95>(input)
}

pub(crate) fn decode_type_310<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 96], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<96>(input)
}

pub(crate) fn decode_type_311<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 97], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<97>(input)
}

pub(crate) fn decode_type_312<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 98], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<98>(input)
}

pub(crate) fn decode_type_313<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 99], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<99>(input)
}

pub(crate) fn decode_type_314<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 100], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<100>(input)
}

pub(crate) fn decode_type_315<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 101], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<101>(input)
}

pub(crate) fn decode_type_316<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 102], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<102>(input)
}

pub(crate) fn decode_type_317<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 103], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<103>(input)
}

pub(crate) fn decode_type_318<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 104], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<104>(input)
}

pub(crate) fn decode_type_319<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 105], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<105>(input)
}

pub(crate) fn decode_type_320<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 106], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<106>(input)
}

pub(crate) fn decode_type_321<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 107], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<107>(input)
}

pub(crate) fn decode_type_322<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 108], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<108>(input)
}

pub(crate) fn decode_type_323<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 109], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<109>(input)
}

pub(crate) fn decode_type_324<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 110], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<110>(input)
}

pub(crate) fn decode_type_325<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 111], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<111>(input)
}

pub(crate) fn decode_type_326<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 112], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<112>(input)
}

pub(crate) fn decode_type_327<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 113], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<113>(input)
}

pub(crate) fn decode_type_328<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 114], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<114>(input)
}

pub(crate) fn decode_type_329<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 115], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<115>(input)
}

pub(crate) fn decode_type_330<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 116], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<116>(input)
}

pub(crate) fn decode_type_331<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 117], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<117>(input)
}

pub(crate) fn decode_type_332<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 118], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<118>(input)
}

pub(crate) fn decode_type_333<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 119], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<119>(input)
}

pub(crate) fn decode_type_334<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 120], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<120>(input)
}

pub(crate) fn decode_type_335<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 121], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<121>(input)
}

pub(crate) fn decode_type_336<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 122], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<122>(input)
}

pub(crate) fn decode_type_337<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 123], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<123>(input)
}

pub(crate) fn decode_type_338<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 124], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<124>(input)
}

pub(crate) fn decode_type_339<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 125], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<125>(input)
}

pub(crate) fn decode_type_340<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 126], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<126>(input)
}

pub(crate) fn decode_type_341<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 127], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<127>(input)
}

pub(crate) fn decode_type_342<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 128], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<128>(input)
}

pub(crate) fn decode_type_343<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_344<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_345<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::Data<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_219), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_219(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_219), tail))
}

pub(crate) fn decode_type_349<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::SpConsensusGrandpaPublic, u64)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_350), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_350(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_350), tail))
}

pub(crate) fn decode_type_350<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::SpConsensusGrandpaPublic, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_351(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_351<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SpConsensusGrandpaPublic, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_1(cur, child)?;
    Ok((crate::types::SpConsensusGrandpaPublic(f0), cur))
}

pub(crate) fn decode_type_352<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::PqAuthorityId<'a>>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_353(input, child)
}

pub(crate) fn decode_type_353<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::PqAuthorityId<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_36), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_36(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_36), tail))
}

pub(crate) fn decode_type_354<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RecycleOrBurnEnum, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::RecycleOrBurnEnum::Burn, rest)),
        1 => Ok((crate::types::RecycleOrBurnEnum::Recycle, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_355<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FixedI128, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_356(cur, child)?;
    Ok((crate::types::FixedI128 { bits: f0 }, cur))
}

pub(crate) fn decode_type_356<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(i128, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<16>(input)?;
    Ok((i128::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_358<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FixedI128, &'a [u8]), DecodeError> {
    decode_type_355(input, depth)
}

pub(crate) fn decode_type_367<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FixedPointFixedU128, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_9(cur, child)?;
    Ok((crate::types::FixedPointFixedU128(f0), cur))
}

pub(crate) fn decode_type_370<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionV3View<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_371(cur, child)?;
            Ok((crate::types::TransactionV3View::Legacy(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_375(cur, child)?;
            Ok((crate::types::TransactionV3View::Eip2930(f0), cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_379(cur, child)?;
            Ok((crate::types::TransactionV3View::Eip1559(f0), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_380(cur, child)?;
            Ok((crate::types::TransactionV3View::Eip7702(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_371<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LegacyTransaction<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_114(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    let (f2, cur) = decode_type_114(cur, child)?;
    let (f3, cur) = decode_type_372(cur, child)?;
    let (f4, cur) = decode_type_114(cur, child)?;
    let (f5, cur) = decode_type_15(cur, child)?;
    let (f6, cur) = decode_type_373(cur, child)?;
    Ok((
        crate::types::LegacyTransaction {
            nonce: f0,
            gas_price: f1,
            gas_limit: f2,
            action: f3,
            value: f4,
            input: f5,
            signature: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_372<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionAction, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_55(cur, child)?;
            Ok((crate::types::TransactionAction::Call(f0), cur))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::TransactionAction::Create, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_373<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LegacyTransactionSignature, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_374(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    let (f2, cur) = decode_type_14(cur, child)?;
    Ok((crate::types::LegacyTransactionSignature { v: f0, r: f1, s: f2 }, cur))
}

pub(crate) fn decode_type_374<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionRecoveryId, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::TransactionRecoveryId(f0), cur))
}

pub(crate) fn decode_type_375<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Eip2930TransactionView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    let (f2, cur) = decode_type_114(cur, child)?;
    let (f3, cur) = decode_type_114(cur, child)?;
    let (f4, cur) = decode_type_372(cur, child)?;
    let (f5, cur) = decode_type_114(cur, child)?;
    let (f6, cur) = decode_type_15(cur, child)?;
    let (f7, cur) = decode_type_376(cur, child)?;
    let (f8, cur) = decode_type_378(cur, child)?;
    Ok((
        crate::types::Eip2930TransactionView {
            chain_id: f0,
            nonce: f1,
            gas_price: f2,
            gas_limit: f3,
            action: f4,
            value: f5,
            input: f6,
            access_list: f7,
            signature: f8,
        },
        cur,
    ))
}

pub(crate) fn decode_type_376<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AccessListItemView<'a>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_377), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_377(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_377), tail))
}

pub(crate) fn decode_type_377<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AccessListItemView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_55(cur, child)?;
    let (f1, cur) = decode_type_52(cur, child)?;
    Ok((crate::types::AccessListItemView { address: f0, storage_keys: f1 }, cur))
}

pub(crate) fn decode_type_378<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Eip2930TransactionSignature, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    let (f2, cur) = decode_type_14(cur, child)?;
    Ok((crate::types::Eip2930TransactionSignature { odd_y_parity: f0, r: f1, s: f2 }, cur))
}

pub(crate) fn decode_type_379<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Eip1559TransactionView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    let (f2, cur) = decode_type_114(cur, child)?;
    let (f3, cur) = decode_type_114(cur, child)?;
    let (f4, cur) = decode_type_114(cur, child)?;
    let (f5, cur) = decode_type_372(cur, child)?;
    let (f6, cur) = decode_type_114(cur, child)?;
    let (f7, cur) = decode_type_15(cur, child)?;
    let (f8, cur) = decode_type_376(cur, child)?;
    let (f9, cur) = decode_type_378(cur, child)?;
    Ok((
        crate::types::Eip1559TransactionView {
            chain_id: f0,
            nonce: f1,
            max_priority_fee_per_gas: f2,
            max_fee_per_gas: f3,
            gas_limit: f4,
            action: f5,
            value: f6,
            input: f7,
            access_list: f8,
            signature: f9,
        },
        cur,
    ))
}

pub(crate) fn decode_type_380<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Eip7702TransactionView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    let (f2, cur) = decode_type_114(cur, child)?;
    let (f3, cur) = decode_type_114(cur, child)?;
    let (f4, cur) = decode_type_114(cur, child)?;
    let (f5, cur) = decode_type_372(cur, child)?;
    let (f6, cur) = decode_type_114(cur, child)?;
    let (f7, cur) = decode_type_15(cur, child)?;
    let (f8, cur) = decode_type_376(cur, child)?;
    let (f9, cur) = decode_type_381(cur, child)?;
    let (f10, cur) = decode_type_378(cur, child)?;
    Ok((
        crate::types::Eip7702TransactionView {
            chain_id: f0,
            nonce: f1,
            max_priority_fee_per_gas: f2,
            max_fee_per_gas: f3,
            gas_limit: f4,
            destination: f5,
            value: f6,
            data: f7,
            access_list: f8,
            authorization_list: f9,
            signature: f10,
        },
        cur,
    ))
}

pub(crate) fn decode_type_381<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AuthorizationListItem>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_382), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_382(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_382), tail))
}

pub(crate) fn decode_type_382<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AuthorizationListItem, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_55(cur, child)?;
    let (f2, cur) = decode_type_114(cur, child)?;
    let (f3, cur) = decode_type_383(cur, child)?;
    Ok((
        crate::types::AuthorizationListItem { chain_id: f0, address: f1, nonce: f2, signature: f3 },
        cur,
    ))
}

pub(crate) fn decode_type_383<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MalleableTransactionSignature, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    let (f2, cur) = decode_type_14(cur, child)?;
    Ok((crate::types::MalleableTransactionSignature { odd_y_parity: f0, r: f1, s: f2 }, cur))
}

pub(crate) fn decode_type_388<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::H160>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_55), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_55(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_55), tail))
}

pub(crate) fn decode_type_394<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Pulse<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_395(cur, child)?;
    let (f2, cur) = decode_type_396(cur, child)?;
    Ok((crate::types::Pulse { round: f0, randomness: f1, signature: f2 }, cur))
}

pub(crate) fn decode_type_395<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_396<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_400<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_403<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BeaconConfiguration<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_404(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_395(cur, child)?;
    let (f4, cur) = decode_type_395(cur, child)?;
    let (f5, cur) = decode_type_395(cur, child)?;
    let (f6, cur) = decode_type_405(cur, child)?;
    Ok((
        crate::types::BeaconConfiguration {
            public_key: f0,
            period: f1,
            genesis_time: f2,
            hash: f3,
            group_hash: f4,
            scheme_id: f5,
            metadata: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_404<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_405<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Metadata<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_395(cur, child)?;
    Ok((crate::types::Metadata { beacon_id: f0 }, cur))
}

pub(crate) fn decode_type_412<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(i64, &'a [u8]), DecodeError> {
    let _ = depth;
    let (bytes, rest) = crate::codec::take_chunk::<8>(input)?;
    Ok((i64::from_le_bytes(bytes), rest))
}

pub(crate) fn decode_type_414<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::TaoBalance>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_182(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_415<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Determinism, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::Determinism::Enforced, rest)),
        1 => Ok((crate::types::Determinism::Relaxed, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_418<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_419<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_425<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Perbill, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::Perbill(f0), cur))
}

pub(crate) fn decode_type_436<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorHashedDescriptor, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    let (f1, cur) = decode_type_134(cur, child)?;
    let (f2, cur) = decode_type_1(cur, child)?;
    Ok((
        crate::types::SubtensorHashedDescriptor { version: f0, scheme: f1, initial_commitment: f2 },
        cur,
    ))
}

pub(crate) fn decode_type_437<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MldsaDescriptor, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    let (f1, cur) = decode_type_2(cur, child)?;
    let (f2, cur) = decode_type_171(cur, child)?;
    Ok((crate::types::MldsaDescriptor { version: f0, algorithm: f1, initial_commitment: f2 }, cur))
}

pub(crate) fn decode_type_438<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DerivedDescriptorView<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_43(cur, child)?;
            let (f1, cur) = decode_type_439(cur, child)?;
            Ok((
                crate::types::DerivedDescriptorView::Multisig { threshold: f0, signatories: f1 },
                cur,
            ))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_43(cur, child)?;
            Ok((crate::types::DerivedDescriptorView::Derivative { parent: f0, index: f1 }, cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_0(cur, child)?;
            let (f1, cur) = decode_type_395(cur, child)?;
            let (f2, cur) = decode_type_43(cur, child)?;
            let (f3, cur) = decode_type_4(cur, child)?;
            let (f4, cur) = decode_type_4(cur, child)?;
            Ok((
                crate::types::DerivedDescriptorView::PureProxy {
                    spawner: f0,
                    proxy_type: f1,
                    index: f2,
                    height: f3,
                    extrinsic_index: f4,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_439<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AccountId32>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_183(input, child)
}

pub(crate) fn decode_type_447<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SpRuntimeHeaderView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_14(cur, child)?;
    let (f1, cur) = decode_type_143(cur, child)?;
    let (f2, cur) = decode_type_14(cur, child)?;
    let (f3, cur) = decode_type_14(cur, child)?;
    let (f4, cur) = decode_type_16(cur, child)?;
    Ok((
        crate::types::SpRuntimeHeaderView {
            parent_hash: f0,
            number: f1,
            state_root: f2,
            extrinsics_root: f3,
            digest: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_448<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FpSelfContainedUncheckedExtrinsic<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_469(cur, child)?;
    Ok((crate::types::FpSelfContainedUncheckedExtrinsic(f0), cur))
}

pub(crate) fn decode_type_469<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SpRuntimeUncheckedExtrinsic<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    Ok((crate::types::SpRuntimeUncheckedExtrinsic(f0), cur))
}

pub(crate) fn decode_type_470<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::FpSelfContainedUncheckedExtrinsic<'a>>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_448), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_448(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_448), tail))
}

pub(crate) fn decode_type_471<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::H256>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_52(input, child)
}

pub(crate) fn decode_type_472<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::types::Slot, crate::cursor::Cursor<'a, crate::types::PqAuthorityId<'a>>), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_99(cur, child)?;
    let (e1, cur) = decode_type_352(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_473<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::StoredState, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::StoredState::Live, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::StoredState::PendingPause { scheduled_at: f0, delay: f1 }, cur))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::StoredState::Paused, rest))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_4(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::StoredState::PendingResume { scheduled_at: f0, delay: f1 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_474<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::StoredPendingChange<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_475(cur, child)?;
    let (f3, cur) = decode_type_57(cur, child)?;
    Ok((
        crate::types::StoredPendingChange {
            scheduled_at: f0,
            delay: f1,
            next_authorities: f2,
            forced: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_475<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_34(input, child)
}

pub(crate) fn decode_type_476<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::GrandpaError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::GrandpaError::PauseFailed, rest)),
        1 => Ok((crate::types::GrandpaError::ResumeFailed, rest)),
        2 => Ok((crate::types::GrandpaError::ChangePending, rest)),
        3 => Ok((crate::types::GrandpaError::TooSoon, rest)),
        4 => Ok((crate::types::GrandpaError::InvalidKeyOwnershipProof, rest)),
        5 => Ok((crate::types::GrandpaError::InvalidEquivocationProof, rest)),
        6 => Ok((crate::types::GrandpaError::DuplicateOffenceReport, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_477<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BalanceLock>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_480(input, child)
}

pub(crate) fn decode_type_478<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BalanceLock, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_160(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_479(cur, child)?;
    Ok((crate::types::BalanceLock { id: f0, amount: f1, reasons: f2 }, cur))
}

pub(crate) fn decode_type_479<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Reasons, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::Reasons::Fee, rest)),
        1 => Ok((crate::types::Reasons::Misc, rest)),
        2 => Ok((crate::types::Reasons::All, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_480<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BalanceLock>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_478), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_478(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_478), tail))
}

pub(crate) fn decode_type_481<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ReserveData>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_483(input, child)
}

pub(crate) fn decode_type_482<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ReserveData, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_160(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::ReserveData { id: f0, amount: f1 }, cur))
}

pub(crate) fn decode_type_483<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ReserveData>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_482), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_482(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_482), tail))
}

pub(crate) fn decode_type_484<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::IdAmountRuntimeHoldReason>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_490(input, child)
}

pub(crate) fn decode_type_485<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::IdAmountRuntimeHoldReason, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_486(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::IdAmountRuntimeHoldReason { id: f0, amount: f1 }, cur))
}

pub(crate) fn decode_type_486<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RuntimeHoldReason, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_487(cur, child)?;
            Ok((crate::types::RuntimeHoldReason::Preimage(f0), cur))
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_488(cur, child)?;
            Ok((crate::types::RuntimeHoldReason::SafeMode(f0), cur))
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_489(cur, child)?;
            Ok((crate::types::RuntimeHoldReason::Contracts(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_487<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PreimageHoldReason, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::PreimageHoldReason::Preimage, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_488<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SafeModeHoldReason, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SafeModeHoldReason::EnterOrExtend, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_489<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractsHoldReason, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ContractsHoldReason::CodeUploadDepositReserve, rest)),
        1 => Ok((crate::types::ContractsHoldReason::StorageDepositReserve, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_490<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::IdAmountRuntimeHoldReason>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_485), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_485(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_485), tail))
}

pub(crate) fn decode_type_491<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::IdAmountRuntimeFreezeReason>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_494(input, child)
}

pub(crate) fn decode_type_492<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::IdAmountRuntimeFreezeReason, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_493(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::IdAmountRuntimeFreezeReason { id: f0, amount: f1 }, cur))
}

pub(crate) fn decode_type_493<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RuntimeFreezeReason, &'a [u8]), DecodeError> {
    let _ = (input, depth);
    Err(DecodeError::Malformed)
}

pub(crate) fn decode_type_494<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::IdAmountRuntimeFreezeReason>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_492), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_492(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_492), tail))
}

pub(crate) fn decode_type_495<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BalancesError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::BalancesError::VestingBalance, rest)),
        1 => Ok((crate::types::BalancesError::LiquidityRestrictions, rest)),
        2 => Ok((crate::types::BalancesError::InsufficientBalance, rest)),
        3 => Ok((crate::types::BalancesError::ExistentialDeposit, rest)),
        4 => Ok((crate::types::BalancesError::Expendability, rest)),
        5 => Ok((crate::types::BalancesError::ExistingVestingSchedule, rest)),
        6 => Ok((crate::types::BalancesError::DeadAccount, rest)),
        7 => Ok((crate::types::BalancesError::TooManyReserves, rest)),
        8 => Ok((crate::types::BalancesError::TooManyHolds, rest)),
        9 => Ok((crate::types::BalancesError::TooManyFreezes, rest)),
        10 => Ok((crate::types::BalancesError::IssuanceDeactivated, rest)),
        11 => Ok((crate::types::BalancesError::DeltaZero, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_496<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Releases, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::Releases::V1Ancient, rest)),
        1 => Ok((crate::types::Releases::V2, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_497<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, crate::types::AccountId32), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_0(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_500<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::cursor::Cursor<'a, (u64, crate::types::AccountId32)>, u64), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_50(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_501<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DeferredBasketState, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_358(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::DeferredBasketState { generation: f0, rate: f1, debt_count: f2 }, cur))
}

pub(crate) fn decode_type_502<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::DeferredBasketDebt)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_504(input, child)
}

pub(crate) fn decode_type_503<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DeferredBasketDebt, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_358(cur, child)?;
    Ok((crate::types::DeferredBasketDebt { generation: f0, amount: f1 }, cur))
}

pub(crate) fn decode_type_504<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::DeferredBasketDebt)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_505(input, child)
}

pub(crate) fn decode_type_505<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::DeferredBasketDebt)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_506), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_506(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_506), tail))
}

pub(crate) fn decode_type_506<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, crate::types::DeferredBasketDebt), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_503(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_508<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DeferredBasketConversion, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_358(cur, child)?;
    let (f1, cur) = decode_type_358(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::DeferredBasketConversion {
            shares_per_alpha: f0,
            cash_per_alpha: f1,
            debt_count: f2,
        },
        cur,
    ))
}

pub(crate) fn decode_type_509<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubstrateFixedU128, &'a [u8]), DecodeError> {
    decode_type_59(input, depth)
}

pub(crate) fn decode_type_510<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u32, crate::types::H256), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_4(cur, child)?;
    let (e1, cur) = decode_type_14(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_511<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SafeFloat, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_9(cur, child)?;
    let (f1, cur) = decode_type_412(cur, child)?;
    Ok((crate::types::SafeFloat { mantissa: f0, exponent: f1 }, cur))
}

pub(crate) fn decode_type_514<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LockState, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_44(cur, child)?;
    let (f1, cur) = decode_type_59(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::LockState { locked_mass: f0, conviction: f1, last_update: f2 }, cur))
}

pub(crate) fn decode_type_516<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<&'a [u8]>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_15(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_517<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, crate::types::FixedI128), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_358(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_518<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, crate::types::SubstrateFixedU128), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_59(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_519<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((u64, (crate::types::SubstrateFixedU128, crate::types::SubstrateFixedU128)), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_520(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_520<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::types::SubstrateFixedU128, crate::types::SubstrateFixedU128), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_59(cur, child)?;
    let (e1, cur) = decode_type_59(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_521<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Unmatured, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_520(cur, child)?;
    let (f1, cur) = decode_type_59(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::Unmatured { last: f0, withheld: f1, covers: f2, new_covers: f3 }, cur))
}

pub(crate) fn decode_type_522<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u64>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_74(input, child)
}

pub(crate) fn decode_type_525<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetLifecycleState, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SubnetLifecycleState::Registered, rest)),
        1 => Ok((crate::types::SubnetLifecycleState::Started, rest)),
        2 => Ok((crate::types::SubnetLifecycleState::PendingDissolution, rest)),
        3 => Ok((crate::types::SubnetLifecycleState::Dissolving, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_526<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u16, u16), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_43(cur, child)?;
    let (e1, cur) = decode_type_43(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_527<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DissolveCleanupStatus<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_528(cur, child)?;
    let (f2, cur) = decode_type_516(cur, child)?;
    let (f3, cur) = decode_type_529(cur, child)?;
    let (f4, cur) = decode_type_529(cur, child)?;
    Ok((
        crate::types::DissolveCleanupStatus {
            netuid: f0,
            phase: f1,
            last_key: f2,
            subnet_total_alpha_value: f3,
            subnet_distributed_tao: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_528<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DissolveCleanupPhase, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::DissolveCleanupPhase::SubnetRootDividendsRootClaimable, rest)),
        1 => Ok((crate::types::DissolveCleanupPhase::SubnetRootDividendsRootClaimed, rest)),
        2 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakesGetTotalAlphaValue, rest)),
        3 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakesSettleStakes, rest)),
        4 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakesAlpha, rest)),
        5 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakesHotkeyTotals, rest)),
        6 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakesLocks, rest)),
        7 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakesDecayingLocks, rest)),
        8 => Ok((crate::types::DissolveCleanupPhase::AlphaInOutStakes, rest)),
        9 => Ok((crate::types::DissolveCleanupPhase::ProtocolLiquidity, rest)),
        10 => Ok((crate::types::DissolveCleanupPhase::PurgeNetuid, rest)),
        11 => Ok((crate::types::DissolveCleanupPhase::NetworkIsNetworkMember, rest)),
        12 => Ok((crate::types::DissolveCleanupPhase::NetworkParameters, rest)),
        13 => Ok((crate::types::DissolveCleanupPhase::NetworkMapParameters, rest)),
        14 => Ok((crate::types::DissolveCleanupPhase::NetworkUpdateWeightsOnRoot, rest)),
        15 => Ok((crate::types::DissolveCleanupPhase::NetworkChildkeyTake, rest)),
        16 => Ok((crate::types::DissolveCleanupPhase::NetworkChildkeys, rest)),
        17 => Ok((crate::types::DissolveCleanupPhase::NetworkParentkeys, rest)),
        18 => Ok((crate::types::DissolveCleanupPhase::NetworkLastHotkeyEmissionOnNetuid, rest)),
        19 => Ok((crate::types::DissolveCleanupPhase::NetworkTotalHotkeyAlphaLastEpoch, rest)),
        20 => Ok((crate::types::DissolveCleanupPhase::NetworkTransactionKeyLastBlock, rest)),
        21 => Ok((crate::types::DissolveCleanupPhase::NetworkLock, rest)),
        22 => Ok((crate::types::DissolveCleanupPhase::NetworkDecayingLock, rest)),
        23 => Ok((crate::types::DissolveCleanupPhase::SubnetBasketHoldingsToRoot, rest)),
        24 => Ok((crate::types::DissolveCleanupPhase::NetworkPendingBasketDeposits, rest)),
        25 => Ok((crate::types::DissolveCleanupPhase::NetworkAlphaAssetCounters, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_529<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u128>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_9(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_530<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::NetworkRegistrationInfo<'a>>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_531), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_531(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_531), tail))
}

pub(crate) fn decode_type_531<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NetworkRegistrationInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_43(cur, child)?;
    let (f3, cur) = decode_type_70(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_59(cur, child)?;
    let (f6, cur) = decode_type_7(cur, child)?;
    let (f7, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::NetworkRegistrationInfo {
            coldkey: f0,
            hotkey: f1,
            mechid: f2,
            identity: f3,
            lock_amount: f4,
            median_subnet_alpha_price: f5,
            registration_block: f6,
            lock_id: f7,
        },
        cur,
    ))
}

pub(crate) fn decode_type_532<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, crate::types::TaoBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_6(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_534<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (crate::types::AccountId32, u64, u64)>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_535), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_535(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_535), tail))
}

pub(crate) fn decode_type_535<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, u64, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    let (e2, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_536<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, bool>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_10), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_10(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_10), tail))
}

pub(crate) fn decode_type_537<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::PerU16>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_47), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_47(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_47), tail))
}

pub(crate) fn decode_type_539<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u16, u16)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_526), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_526(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_526), tail))
}

pub(crate) fn decode_type_540<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AxonInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_9(cur, child)?;
    let (f3, cur) = decode_type_43(cur, child)?;
    let (f4, cur) = decode_type_2(cur, child)?;
    let (f5, cur) = decode_type_2(cur, child)?;
    let (f6, cur) = decode_type_2(cur, child)?;
    let (f7, cur) = decode_type_2(cur, child)?;
    Ok((
        crate::types::AxonInfo {
            block: f0,
            version: f1,
            ip: f2,
            port: f3,
            ip_type: f4,
            protocol: f5,
            placeholder1: f6,
            placeholder2: f7,
        },
        cur,
    ))
}

pub(crate) fn decode_type_541<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NeuronCertificate<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_542(cur, child)?;
    let (f1, cur) = decode_type_2(cur, child)?;
    Ok((crate::types::NeuronCertificate { public_key: f0, algorithm: f1 }, cur))
}

pub(crate) fn decode_type_542<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_543<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PrometheusInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_9(cur, child)?;
    let (f3, cur) = decode_type_43(cur, child)?;
    let (f4, cur) = decode_type_2(cur, child)?;
    Ok((
        crate::types::PrometheusInfo { block: f0, version: f1, ip: f2, port: f3, ip_type: f4 },
        cur,
    ))
}

pub(crate) fn decode_type_544<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ServiceInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_77(cur, child)?;
    Ok((crate::types::ServiceInfo { url: f0 }, cur))
}

pub(crate) fn decode_type_545<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ChainIdentityV2<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    let (f1, cur) = decode_type_15(cur, child)?;
    let (f2, cur) = decode_type_15(cur, child)?;
    let (f3, cur) = decode_type_15(cur, child)?;
    let (f4, cur) = decode_type_15(cur, child)?;
    let (f5, cur) = decode_type_15(cur, child)?;
    let (f6, cur) = decode_type_15(cur, child)?;
    Ok((
        crate::types::ChainIdentityV2 {
            name: f0,
            url: f1,
            github_repo: f2,
            image: f3,
            discord: f4,
            description: f5,
            additional: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_547<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, crate::types::TaoBalance, crate::types::AlphaBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_6(cur, child)?;
    let (e2, cur) = decode_type_44(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_549<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (crate::types::H256, u64, u64, u64)>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_550), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_550(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_550), tail))
}

pub(crate) fn decode_type_550<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::H256, u64, u64, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_14(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    let (e2, cur) = decode_type_7(cur, child)?;
    let (e3, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1, e2, e3), cur))
}

pub(crate) fn decode_type_552<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::AccountId32, u64, &'a [u8], u64)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_553), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_553(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_553), tail))
}

pub(crate) fn decode_type_553<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, u64, &'a [u8], u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    let (e2, cur) = decode_type_192(cur, child)?;
    let (e3, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1, e2, e3), cur))
}

pub(crate) fn decode_type_554<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::AccountId32, &'a [u8], u64)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_555), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_555(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_555), tail))
}

pub(crate) fn decode_type_555<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, &'a [u8], u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_192(cur, child)?;
    let (e2, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_556<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_557<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, u32), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_4(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_558<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, u32, Option<crate::types::RootClaimHotkeyWork>), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_4(cur, child)?;
    let (e2, cur) = decode_type_559(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_559<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::RootClaimHotkeyWork>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_560(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_560<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RootClaimHotkeyWork, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::RootClaimHotkeyWork { rows: f0, queued: f1, new_rows: f2 }, cur))
}

pub(crate) fn decode_type_561<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::FixedI128)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_562(input, child)
}

pub(crate) fn decode_type_562<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::FixedI128)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_563), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_563(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_563), tail))
}

pub(crate) fn decode_type_563<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, crate::types::FixedI128), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_355(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_564<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaBaselineOf, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_59(cur, child)?;
    let (f1, cur) = decode_type_355(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::BetaBaselineOf {
            price_divisor: f0,
            rate0: f1,
            tr_splice: f2,
            first_block: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_565<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaIndexSnapshotOf, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_59(cur, child)?;
    let (f1, cur) = decode_type_59(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::BetaIndexSnapshotOf { bag_level: f0, stake_level: f1, block: f2 }, cur))
}

pub(crate) fn decode_type_566<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaIndexSweepOf<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    let (f1, cur) = decode_type_9(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_59(cur, child)?;
    Ok((
        crate::types::BetaIndexSweepOf {
            cursor: f0,
            weight_sum: f1,
            rel_bag_sum: f2,
            rel_stake_sum: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_567<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaIndexFundSampleOf, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_59(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    Ok((crate::types::BetaIndexFundSampleOf { nav: f0, display: f1, stake: f2 }, cur))
}

pub(crate) fn decode_type_568<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::H160, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_55(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_570<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u16, u64)>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_572(input, child)
}

pub(crate) fn decode_type_571<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u16, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_43(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_572<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u16, u64)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_571), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_571(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_571), tail))
}

pub(crate) fn decode_type_573<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetLease, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_0(cur, child)?;
    let (f3, cur) = decode_type_196(cur, child)?;
    let (f4, cur) = decode_type_57(cur, child)?;
    let (f5, cur) = decode_type_42(cur, child)?;
    let (f6, cur) = decode_type_6(cur, child)?;
    Ok((
        crate::types::SubnetLease {
            beneficiary: f0,
            coldkey: f1,
            hotkey: f2,
            emissions_share: f3,
            end_block: f4,
            netuid: f5,
            cost: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_575<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MinerCollateralState, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_44(cur, child)?;
    let (f1, cur) = decode_type_59(cur, child)?;
    let (f2, cur) = decode_type_44(cur, child)?;
    let (f3, cur) = decode_type_44(cur, child)?;
    Ok((
        crate::types::MinerCollateralState {
            locked: f0,
            drain_ratio: f1,
            min_locked: f2,
            earned: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_576<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AccountId32>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_183(input, child)
}

pub(crate) fn decode_type_578<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u16>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_43(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_579<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PendingMechWeightDelegateMove, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_43(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_81(cur, child)?;
    Ok((
        crate::types::PendingMechWeightDelegateMove { uid: f0, destination: f1, delegate: f2 },
        cur,
    ))
}

pub(crate) fn decode_type_583<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::GammaDeposit, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_76(cur, child)?;
    let (f2, cur) = decode_type_584(cur, child)?;
    Ok((crate::types::GammaDeposit { coldkey: f0, balance: f1, daily_spend_cap: f2 }, cur))
}

pub(crate) fn decode_type_584<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::GammaDailySpendCap>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_585(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_585<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::GammaDailySpendCap, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_76(cur, child)?;
    let (f1, cur) = decode_type_586(cur, child)?;
    Ok((crate::types::GammaDailySpendCap { cap: f0, bucket: f1 }, cur))
}

pub(crate) fn decode_type_586<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::GammaBalance, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_76(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_587<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AccountId32>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_183(input, child)
}

pub(crate) fn decode_type_588<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_78(input, child)
}

pub(crate) fn decode_type_590<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TaoUsdPriceState, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::TaoUsdPriceState { accepted: f0, feed: f1, fed_at: f2 }, cur))
}

pub(crate) fn decode_type_591<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PalletId, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_160(cur, child)?;
    Ok((crate::types::PalletId(f0), cur))
}

pub(crate) fn decode_type_592<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SubtensorError::RootNetworkDoesNotExist, rest)),
        1 => Ok((crate::types::SubtensorError::InvalidIpType, rest)),
        2 => Ok((crate::types::SubtensorError::InvalidIpAddress, rest)),
        3 => Ok((crate::types::SubtensorError::InvalidPort, rest)),
        4 => Ok((crate::types::SubtensorError::HotKeyNotRegisteredInSubNet, rest)),
        5 => Ok((crate::types::SubtensorError::HotKeyAccountNotExists, rest)),
        6 => Ok((crate::types::SubtensorError::HotKeyNotRegisteredInNetwork, rest)),
        7 => Ok((crate::types::SubtensorError::NonAssociatedColdKey, rest)),
        8 => Ok((crate::types::SubtensorError::NotEnoughStake, rest)),
        9 => Ok((crate::types::SubtensorError::NotEnoughStakeToWithdraw, rest)),
        10 => Ok((crate::types::SubtensorError::NotEnoughStakeToSetWeights, rest)),
        11 => Ok((crate::types::SubtensorError::NotEnoughStakeToSetChildkeys, rest)),
        12 => Ok((crate::types::SubtensorError::NotEnoughBalanceToStake, rest)),
        13 => Ok((crate::types::SubtensorError::BalanceWithdrawalError, rest)),
        14 => Ok((crate::types::SubtensorError::ZeroBalanceAfterWithdrawn, rest)),
        15 => Ok((crate::types::SubtensorError::NeuronNoValidatorPermit, rest)),
        16 => Ok((crate::types::SubtensorError::WeightVecNotEqualSize, rest)),
        17 => Ok((crate::types::SubtensorError::DuplicateUids, rest)),
        18 => Ok((crate::types::SubtensorError::UidVecContainInvalidOne, rest)),
        19 => Ok((crate::types::SubtensorError::WeightVecLengthIsLow, rest)),
        20 => Ok((crate::types::SubtensorError::TooManyRegistrationsThisBlock, rest)),
        21 => Ok((crate::types::SubtensorError::HotKeyAlreadyRegisteredInSubNet, rest)),
        22 => Ok((crate::types::SubtensorError::NewHotKeyIsSameWithOld, rest)),
        23 => Ok((crate::types::SubtensorError::NewHotKeyNotCleanForRootSwap, rest)),
        24 => Ok((crate::types::SubtensorError::InvalidWorkBlock, rest)),
        25 => Ok((crate::types::SubtensorError::InvalidDifficulty, rest)),
        26 => Ok((crate::types::SubtensorError::InvalidSeal, rest)),
        27 => Ok((crate::types::SubtensorError::MaxWeightExceeded, rest)),
        28 => Ok((crate::types::SubtensorError::HotKeyAlreadyDelegate, rest)),
        29 => Ok((crate::types::SubtensorError::SettingWeightsTooFast, rest)),
        30 => Ok((crate::types::SubtensorError::IncorrectWeightVersionKey, rest)),
        31 => Ok((crate::types::SubtensorError::ServingRateLimitExceeded, rest)),
        32 => Ok((crate::types::SubtensorError::UidsLengthExceedUidsInSubNet, rest)),
        33 => Ok((crate::types::SubtensorError::NetworkTxRateLimitExceeded, rest)),
        34 => Ok((crate::types::SubtensorError::DelegateTxRateLimitExceeded, rest)),
        35 => Ok((crate::types::SubtensorError::HotKeySetTxRateLimitExceeded, rest)),
        36 => Ok((crate::types::SubtensorError::StakingRateLimitExceeded, rest)),
        37 => Ok((crate::types::SubtensorError::SubNetRegistrationDisabled, rest)),
        38 => Ok((crate::types::SubtensorError::TooManyRegistrationsThisInterval, rest)),
        39 => Ok((crate::types::SubtensorError::TransactorAccountShouldBeHotKey, rest)),
        40 => Ok((crate::types::SubtensorError::FaucetDisabled, rest)),
        41 => Ok((crate::types::SubtensorError::NotSubnetOwner, rest)),
        42 => Ok((crate::types::SubtensorError::RegistrationNotPermittedOnRootSubnet, rest)),
        43 => Ok((crate::types::SubtensorError::StakeTooLowForRoot, rest)),
        44 => Ok((crate::types::SubtensorError::AllNetworksInImmunity, rest)),
        45 => Ok((crate::types::SubtensorError::NotEnoughBalanceToPaySwapHotKey, rest)),
        46 => Ok((crate::types::SubtensorError::NotRootSubnet, rest)),
        47 => Ok((crate::types::SubtensorError::CanNotSetRootNetworkWeights, rest)),
        48 => Ok((crate::types::SubtensorError::NoNeuronIdAvailable, rest)),
        49 => Ok((crate::types::SubtensorError::DelegateTakeTooLow, rest)),
        50 => Ok((crate::types::SubtensorError::DelegateTakeTooHigh, rest)),
        51 => Ok((crate::types::SubtensorError::NoWeightsCommitFound, rest)),
        52 => Ok((crate::types::SubtensorError::InvalidRevealCommitHashNotMatch, rest)),
        53 => Ok((crate::types::SubtensorError::CommitRevealEnabled, rest)),
        54 => Ok((crate::types::SubtensorError::CommitRevealDisabled, rest)),
        55 => Ok((crate::types::SubtensorError::LiquidAlphaDisabled, rest)),
        56 => Ok((crate::types::SubtensorError::AlphaHighTooLow, rest)),
        57 => Ok((crate::types::SubtensorError::AlphaLowOutOfRange, rest)),
        58 => Ok((crate::types::SubtensorError::ColdKeyAlreadyAssociated, rest)),
        59 => Ok((crate::types::SubtensorError::NotEnoughBalanceToPaySwapColdKey, rest)),
        60 => Ok((crate::types::SubtensorError::InvalidChild, rest)),
        61 => Ok((crate::types::SubtensorError::DuplicateChild, rest)),
        62 => Ok((crate::types::SubtensorError::ProportionOverflow, rest)),
        63 => Ok((crate::types::SubtensorError::TooManyChildren, rest)),
        64 => Ok((crate::types::SubtensorError::TxRateLimitExceeded, rest)),
        65 => Ok((crate::types::SubtensorError::ColdkeySwapAnnouncementNotFound, rest)),
        66 => Ok((crate::types::SubtensorError::ColdkeySwapTooEarly, rest)),
        67 => Ok((crate::types::SubtensorError::ColdkeySwapReannouncedTooEarly, rest)),
        68 => Ok((crate::types::SubtensorError::AnnouncedColdkeyHashDoesNotMatch, rest)),
        69 => Ok((crate::types::SubtensorError::ColdkeySwapAlreadyDisputed, rest)),
        70 => Ok((crate::types::SubtensorError::NewColdKeyIsHotkey, rest)),
        71 => Ok((crate::types::SubtensorError::InvalidChildkeyTake, rest)),
        72 => Ok((crate::types::SubtensorError::TxChildkeyTakeRateLimitExceeded, rest)),
        73 => Ok((crate::types::SubtensorError::InvalidIdentity, rest)),
        74 => Ok((crate::types::SubtensorError::MechanismDoesNotExist, rest)),
        75 => Ok((crate::types::SubtensorError::StakeUnavailable, rest)),
        76 => Ok((crate::types::SubtensorError::SubnetNotExists, rest)),
        77 => Ok((crate::types::SubtensorError::TooManyUnrevealedCommits, rest)),
        78 => Ok((crate::types::SubtensorError::ExpiredWeightCommit, rest)),
        79 => Ok((crate::types::SubtensorError::RevealTooEarly, rest)),
        80 => Ok((crate::types::SubtensorError::InputLengthsUnequal, rest)),
        81 => Ok((crate::types::SubtensorError::CommittingWeightsTooFast, rest)),
        82 => Ok((crate::types::SubtensorError::AmountTooLow, rest)),
        83 => Ok((crate::types::SubtensorError::InsufficientLiquidity, rest)),
        84 => Ok((crate::types::SubtensorError::SlippageTooHigh, rest)),
        85 => Ok((crate::types::SubtensorError::TransferDisallowed, rest)),
        86 => Ok((crate::types::SubtensorError::ActivityCutoffTooLow, rest)),
        87 => Ok((crate::types::SubtensorError::CallDisabled, rest)),
        88 => Ok((crate::types::SubtensorError::FirstEmissionBlockNumberAlreadySet, rest)),
        89 => Ok((crate::types::SubtensorError::NeedWaitingMoreBlocksToStarCall, rest)),
        90 => Ok((crate::types::SubtensorError::NotEnoughAlphaOutToRecycle, rest)),
        91 => Ok((crate::types::SubtensorError::CannotBurnOrRecycleOnRootSubnet, rest)),
        92 => Ok((crate::types::SubtensorError::UnableToRecoverPublicKey, rest)),
        93 => Ok((crate::types::SubtensorError::InvalidRecoveredPublicKey, rest)),
        94 => Ok((crate::types::SubtensorError::SubtokenDisabled, rest)),
        95 => Ok((crate::types::SubtensorError::HotKeySwapOnSubnetIntervalNotPassed, rest)),
        96 => Ok((crate::types::SubtensorError::KeepStakeBlockedByCollateral, rest)),
        97 => Ok((crate::types::SubtensorError::SameNetuid, rest)),
        98 => Ok((crate::types::SubtensorError::InsufficientTaoBalance, rest)),
        99 => Ok((crate::types::SubtensorError::InvalidLeaseBeneficiary, rest)),
        100 => Ok((crate::types::SubtensorError::LeaseCannotEndInThePast, rest)),
        101 => Ok((crate::types::SubtensorError::LeaseNetuidNotFound, rest)),
        102 => Ok((crate::types::SubtensorError::LeaseDoesNotExist, rest)),
        103 => Ok((crate::types::SubtensorError::LeaseHasNoEndBlock, rest)),
        104 => Ok((crate::types::SubtensorError::LeaseHasNotEnded, rest)),
        105 => Ok((crate::types::SubtensorError::Overflow, rest)),
        106 => Ok((crate::types::SubtensorError::BeneficiaryDoesNotOwnHotkey, rest)),
        107 => Ok((crate::types::SubtensorError::ExpectedBeneficiaryOrigin, rest)),
        108 => Ok((crate::types::SubtensorError::AdminActionProhibitedDuringWeightsWindow, rest)),
        109 => Ok((crate::types::SubtensorError::SymbolDoesNotExist, rest)),
        110 => Ok((crate::types::SubtensorError::SymbolAlreadyInUse, rest)),
        111 => Ok((crate::types::SubtensorError::IncorrectCommitRevealVersion, rest)),
        112 => Ok((crate::types::SubtensorError::InvalidRevealRound, rest)),
        113 => Ok((crate::types::SubtensorError::RevealPeriodTooLarge, rest)),
        114 => Ok((crate::types::SubtensorError::RevealPeriodTooSmall, rest)),
        115 => Ok((crate::types::SubtensorError::InvalidValue, rest)),
        116 => Ok((crate::types::SubtensorError::SubnetLimitReached, rest)),
        117 => Ok((crate::types::SubtensorError::CannotAffordLockCost, rest)),
        118 => Ok((crate::types::SubtensorError::EvmKeyAssociateRateLimitExceeded, rest)),
        119 => Ok((crate::types::SubtensorError::EvmKeyAssociationLimitExceeded, rest)),
        120 => Ok((crate::types::SubtensorError::SameAutoStakeHotkeyAlreadySet, rest)),
        121 => Ok((crate::types::SubtensorError::UidMapCouldNotBeCleared, rest)),
        122 => Ok((crate::types::SubtensorError::TrimmingWouldExceedMaxImmunePercentage, rest)),
        123 => Ok((crate::types::SubtensorError::ChildParentInconsistency, rest)),
        124 => Ok((crate::types::SubtensorError::InvalidRootClaimThreshold, rest)),
        125 => Ok((crate::types::SubtensorError::TooManyUiDsPerMechanism, rest)),
        126 => Ok((crate::types::SubtensorError::VotingPowerTrackingNotEnabled, rest)),
        127 => Ok((crate::types::SubtensorError::InvalidVotingPowerEmaAlpha, rest)),
        128 => Ok((crate::types::SubtensorError::Deprecated, rest)),
        129 => Ok((crate::types::SubtensorError::SubnetBuybackRateLimitExceeded, rest)),
        130 => Ok((crate::types::SubtensorError::NetworkDissolveAlreadyQueued, rest)),
        131 => Ok((crate::types::SubtensorError::AddStakeBurnRateLimitExceeded, rest)),
        132 => Ok((crate::types::SubtensorError::ColdkeySwapAnnounced, rest)),
        133 => Ok((crate::types::SubtensorError::ColdkeySwapDisputed, rest)),
        134 => Ok((crate::types::SubtensorError::ColdkeySwapClearTooEarly, rest)),
        135 => Ok((crate::types::SubtensorError::DisabledTemporarily, rest)),
        136 => Ok((crate::types::SubtensorError::RegistrationPriceLimitExceeded, rest)),
        137 => Ok((crate::types::SubtensorError::LockHotkeyMismatch, rest)),
        138 => Ok((crate::types::SubtensorError::InsufficientStakeForLock, rest)),
        139 => Ok((crate::types::SubtensorError::NoExistingLock, rest)),
        140 => Ok((crate::types::SubtensorError::ActiveLockExists, rest)),
        141 => Ok((crate::types::SubtensorError::CannotUseSystemAccount, rest)),
        142 => Ok((crate::types::SubtensorError::UnlockAmountTooHigh, rest)),
        143 => Ok((crate::types::SubtensorError::WaitingForDissolvedSubnetCleanup, rest)),
        144 => Ok((crate::types::SubtensorError::TempoOutOfBounds, rest)),
        145 => Ok((crate::types::SubtensorError::ActivityCutoffFactorMilliOutOfBounds, rest)),
        146 => Ok((crate::types::SubtensorError::EpochTriggerAlreadyPending, rest)),
        147 => Ok((crate::types::SubtensorError::AutoEpochAlreadyImminent, rest)),
        148 => Ok((crate::types::SubtensorError::DynamicTempoBlockedByCommitReveal, rest)),
        149 => Ok((crate::types::SubtensorError::AccountRejectsLockedAlpha, rest)),
        150 => Ok((crate::types::SubtensorError::LockIdOverFlow, rest)),
        151 => Ok((crate::types::SubtensorError::StartCallNotReady, rest)),
        152 => Ok((crate::types::SubtensorError::InsufficientAlphaBalance, rest)),
        153 => Ok((crate::types::SubtensorError::ColdkeyCollateralIncomplete, rest)),
        154 => Ok((crate::types::SubtensorError::ColdkeyCollateralPositionsFull, rest)),
        155 => Ok((crate::types::SubtensorError::BasketHasNoWeights, rest)),
        156 => Ok((crate::types::SubtensorError::RootStakeLocked, rest)),
        157 => Ok((crate::types::SubtensorError::BetaBasketSeedInProgress, rest)),
        158 => Ok((crate::types::SubtensorError::RootWeightSettingDisabled, rest)),
        159 => Ok((crate::types::SubtensorError::RootClaimTooHeavy, rest)),
        160 => Ok((crate::types::SubtensorError::RootWeightCapExceeded, rest)),
        161 => Ok((crate::types::SubtensorError::BasketDepositPending, rest)),
        162 => Ok((crate::types::SubtensorError::InvalidBatchLength, rest)),
        163 => Ok((crate::types::SubtensorError::TooManyStakingHotkeys, rest)),
        164 => Ok((crate::types::SubtensorError::ColdkeySwapTooHeavy, rest)),
        165 => Ok((crate::types::SubtensorError::BasketConcentrationCapExceeded, rest)),
        166 => Ok((crate::types::SubtensorError::BasketTradingDisabled, rest)),
        167 => Ok((crate::types::SubtensorError::BasketTradingFrozen, rest)),
        168 => Ok((crate::types::SubtensorError::BasketTurnoverBudgetExceeded, rest)),
        169 => Ok((crate::types::SubtensorError::BasketSameSubnet, rest)),
        170 => Ok((crate::types::SubtensorError::BasketLiquidityCapExceeded, rest)),
        171 => Ok((crate::types::SubtensorError::BasketMinOutNotMet, rest)),
        172 => Ok((crate::types::SubtensorError::BasketSwapBatchEmpty, rest)),
        173 => Ok((crate::types::SubtensorError::CommitPayloadTooLarge, rest)),
        174 => Ok((crate::types::SubtensorError::CommitQueueFull, rest)),
        175 => Ok((crate::types::SubtensorError::AccountRejectsStakingHotkeyGrowth, rest)),
        176 => Ok((crate::types::SubtensorError::EmissionWeightsLengthMismatch, rest)),
        177 => Ok((crate::types::SubtensorError::EmissionWeightIndexOutOfRange, rest)),
        178 => Ok((crate::types::SubtensorError::EmissionWeightIndexDuplicated, rest)),
        179 => Ok((crate::types::SubtensorError::EmissionWeightsDoNotSumToOne, rest)),
        180 => Ok((crate::types::SubtensorError::BurnEmissionMustBeZero, rest)),
        181 => Ok((crate::types::SubtensorError::RecycleEmissionMustBeZero, rest)),
        182 => Ok((crate::types::SubtensorError::OwnerEmissionAboveMaximum, rest)),
        183 => Ok((crate::types::SubtensorError::LeasedSubnetOwnerCutBelowMinimum, rest)),
        184 => Ok((crate::types::SubtensorError::ValidatorEmissionAboveMaximum, rest)),
        185 => Ok((crate::types::SubtensorError::ValidatorEmissionTooLowToPreserveRoot, rest)),
        186 => Ok((crate::types::SubtensorError::MinerEmissionBelowMinimum, rest)),
        187 => Ok((crate::types::SubtensorError::EmissionWeightsNotSettableOnRoot, rest)),
        188 => Ok((crate::types::SubtensorError::ColdkeySwapDestinationReserved, rest)),
        189 => Ok((crate::types::SubtensorError::ColdkeySwapDestinationReservationNotFound, rest)),
        190 => Ok((crate::types::SubtensorError::HotkeyOwnerPolicyViolation, rest)),
        191 => Ok((crate::types::SubtensorError::TaoUsdPriceUnavailable, rest)),
        192 => Ok((crate::types::SubtensorError::GammaDisabled, rest)),
        193 => Ok((crate::types::SubtensorError::TooManyGammaDeposits, rest)),
        194 => Ok((crate::types::SubtensorError::GammaDepositDoesNotExist, rest)),
        195 => Ok((crate::types::SubtensorError::GammaDepositNotEmpty, rest)),
        196 => Ok((crate::types::SubtensorError::GammaDepositSpenderMismatch, rest)),
        197 => Ok((crate::types::SubtensorError::GammaDepositDailySpendCapMismatch, rest)),
        198 => Ok((crate::types::SubtensorError::NotGammaDepositSpender, rest)),
        199 => Ok((crate::types::SubtensorError::InsufficientGammaBalance, rest)),
        200 => Ok((crate::types::SubtensorError::GammaDepositDailySpendCapExceeded, rest)),
        201 => Ok((crate::types::SubtensorError::BurnRecycleEmissionAboveMaximum, rest)),
        202 => Ok((crate::types::SubtensorError::EmissionSlotsNotAscending, rest)),
        203 => Ok((crate::types::SubtensorError::GammaEmissionAboveMaximum, rest)),
        204 => Ok((crate::types::SubtensorError::GammaEmissionTargetNotWhitelisted, rest)),
        205 => Ok((crate::types::SubtensorError::TooManyGammaShares, rest)),
        206 => Ok((crate::types::SubtensorError::GammaEmissionNotSettableOnLeasedSubnet, rest)),
        207 => Ok((crate::types::SubtensorError::ServiceDoesNotExist, rest)),
        208 => Ok((crate::types::SubtensorError::NotMechWeightDelegate, rest)),
        209 => Ok((crate::types::SubtensorError::TooManyWeightsForNullMechanism, rest)),
        210 => Ok((crate::types::SubtensorError::HotkeyStillInUse, rest)),
        211 => Ok((crate::types::SubtensorError::NewColdKeyIsSameWithOld, rest)),
        212 => Ok((crate::types::SubtensorError::ColdkeySwapDestinationHasLendingPositions, rest)),
        213 => Ok((crate::types::SubtensorError::LendingSwapNotFilled, rest)),
        214 => Ok((crate::types::SubtensorError::BasketSellAllowanceExceeded, rest)),
        215 => Ok((crate::types::SubtensorError::InvalidPoolLiquidityTaxBps, rest)),
        216 => Ok((crate::types::SubtensorError::InvalidStakerYieldHalfLife, rest)),
        217 => Ok((crate::types::SubtensorError::SubnetOwnerRemarkTooLong, rest)),
        218 => Ok((crate::types::SubtensorError::ColdkeySwapDestinationNotAllowed, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_593<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorUtilityError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SubtensorUtilityError::TooManyCalls, rest)),
        1 => Ok((crate::types::SubtensorUtilityError::InvalidDerivedAccount, rest)),
        2 => Ok((crate::types::SubtensorUtilityError::SafeDerivationFailed, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_594<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SudoError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SudoError::RequireSudo, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_596<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Multisig<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_86(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_0(cur, child)?;
    let (f3, cur) = decode_type_597(cur, child)?;
    Ok((crate::types::Multisig { when: f0, deposit: f1, depositor: f2, approvals: f3 }, cur))
}

pub(crate) fn decode_type_597<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AccountId32>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_183(input, child)
}

pub(crate) fn decode_type_598<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MultisigError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::MultisigError::MinimumThreshold, rest)),
        1 => Ok((crate::types::MultisigError::AlreadyApproved, rest)),
        2 => Ok((crate::types::MultisigError::NoApprovalsNeeded, rest)),
        3 => Ok((crate::types::MultisigError::TooFewSignatories, rest)),
        4 => Ok((crate::types::MultisigError::TooManySignatories, rest)),
        5 => Ok((crate::types::MultisigError::SignatoriesOutOfOrder, rest)),
        6 => Ok((crate::types::MultisigError::SenderInSignatories, rest)),
        7 => Ok((crate::types::MultisigError::NotFound, rest)),
        8 => Ok((crate::types::MultisigError::NotOwner, rest)),
        9 => Ok((crate::types::MultisigError::NoTimepoint, rest)),
        10 => Ok((crate::types::MultisigError::WrongTimepoint, rest)),
        11 => Ok((crate::types::MultisigError::UnexpectedTimepoint, rest)),
        12 => Ok((crate::types::MultisigError::MaxWeightTooLow, rest)),
        13 => Ok((crate::types::MultisigError::AlreadyStored, rest)),
        14 => Ok((crate::types::MultisigError::SafeDerivationFailed, rest)),
        15 => Ok((crate::types::MultisigError::InvalidSafeAccountId, rest)),
        16 => Ok((crate::types::MultisigError::ThresholdTooHigh, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_599<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OldRequestStatus, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_532(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::OldRequestStatus::Unrequested { deposit: f0, len: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_600(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            let (f2, cur) = decode_type_57(cur, child)?;
            Ok((crate::types::OldRequestStatus::Requested { deposit: f0, count: f1, len: f2 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_600<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<(crate::types::AccountId32, crate::types::TaoBalance)>, &'a [u8]), DecodeError>
{
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_532(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_601<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RequestStatus, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_603(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::RequestStatus::Unrequested { ticket: f0, len: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_604(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            let (f2, cur) = decode_type_57(cur, child)?;
            Ok((
                crate::types::RequestStatus::Requested {
                    maybe_ticket: f0,
                    count: f1,
                    maybe_len: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_602<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::HoldConsideration, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::HoldConsideration(f0), cur))
}

pub(crate) fn decode_type_603<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, crate::types::HoldConsideration), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_602(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_604<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Option<(crate::types::AccountId32, crate::types::HoldConsideration)>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_603(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_606<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_607<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PreimageError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::PreimageError::TooBig, rest)),
        1 => Ok((crate::types::PreimageError::AlreadyNoted, rest)),
        2 => Ok((crate::types::PreimageError::NotAuthorized, rest)),
        3 => Ok((crate::types::PreimageError::NotNoted, rest)),
        4 => Ok((crate::types::PreimageError::Requested, rest)),
        5 => Ok((crate::types::PreimageError::NotRequested, rest)),
        6 => Ok((crate::types::PreimageError::TooMany, rest)),
        7 => Ok((crate::types::PreimageError::TooFew, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_608<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, Option<crate::types::Scheduled<'a>>>, &'a [u8]), DecodeError>
{
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_613(input, child)
}

pub(crate) fn decode_type_609<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::Scheduled<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_610(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_610<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Scheduled<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_90(cur, child)?;
    let (f1, cur) = decode_type_2(cur, child)?;
    let (f2, cur) = decode_type_611(cur, child)?;
    let (f3, cur) = decode_type_213(cur, child)?;
    let (f4, cur) = decode_type_205(cur, child)?;
    Ok((
        crate::types::Scheduled {
            maybe_id: f0,
            priority: f1,
            call: f2,
            maybe_periodic: f3,
            origin: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_611<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Bounded<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            Ok((crate::types::Bounded::Legacy { hash: f0 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_612(cur, child)?;
            Ok((crate::types::Bounded::Inline(f0), cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_14(cur, child)?;
            let (f1, cur) = decode_type_4(cur, child)?;
            Ok((crate::types::Bounded::Lookup { hash: f0, len: f1 }, cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_612<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_613<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, Option<crate::types::Scheduled<'a>>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_609), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_609(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_609), tail))
}

pub(crate) fn decode_type_614<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RetryConfig, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    let (f1, cur) = decode_type_2(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::RetryConfig { total_retries: f0, remaining: f1, period: f2 }, cur))
}

pub(crate) fn decode_type_615<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SchedulerError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SchedulerError::FailedToSchedule, rest)),
        1 => Ok((crate::types::SchedulerError::NotFound, rest)),
        2 => Ok((crate::types::SchedulerError::TargetBlockNumberInPast, rest)),
        3 => Ok((crate::types::SchedulerError::RescheduleNoChange, rest)),
        4 => Ok((crate::types::SchedulerError::Named, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_616<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (crate::cursor::Cursor<'a, crate::types::ProxyDefinition>, crate::types::TaoBalance),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_617(cur, child)?;
    let (e1, cur) = decode_type_6(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_617<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ProxyDefinition>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_619(input, child)
}

pub(crate) fn decode_type_618<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ProxyDefinition, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_92(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::ProxyDefinition { delegate: f0, proxy_type: f1, delay: f2 }, cur))
}

pub(crate) fn decode_type_619<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ProxyDefinition>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_618), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_618(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_618), tail))
}

pub(crate) fn decode_type_620<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::cursor::Cursor<'a, crate::types::Announcement>, crate::types::TaoBalance), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_621(cur, child)?;
    let (e1, cur) = decode_type_6(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_621<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::Announcement>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_623(input, child)
}

pub(crate) fn decode_type_622<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Announcement, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::Announcement { real: f0, call_hash: f1, height: f2 }, cur))
}

pub(crate) fn decode_type_623<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::Announcement>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_622), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_622(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_622), tail))
}

pub(crate) fn decode_type_624<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorProxyError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SubtensorProxyError::TooMany, rest)),
        1 => Ok((crate::types::SubtensorProxyError::NotFound, rest)),
        2 => Ok((crate::types::SubtensorProxyError::NotProxy, rest)),
        3 => Ok((crate::types::SubtensorProxyError::Unproxyable, rest)),
        4 => Ok((crate::types::SubtensorProxyError::Duplicate, rest)),
        5 => Ok((crate::types::SubtensorProxyError::NoPermission, rest)),
        6 => Ok((crate::types::SubtensorProxyError::Unannounced, rest)),
        7 => Ok((crate::types::SubtensorProxyError::NoSelfProxy, rest)),
        8 => Ok((crate::types::SubtensorProxyError::AnnouncementDepositInvariantViolated, rest)),
        9 => Ok((crate::types::SubtensorProxyError::InvalidDerivedAccountId, rest)),
        10 => Ok((crate::types::SubtensorProxyError::AccountPolicyViolation, rest)),
        11 => Ok((crate::types::SubtensorProxyError::SafeDerivationFailed, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_625<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::AccountId32)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_626(input, child)
}

pub(crate) fn decode_type_626<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::AccountId32)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_497), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_497(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_497), tail))
}

pub(crate) fn decode_type_631<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Registration<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_6(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_217(cur, child)?;
    Ok((crate::types::Registration { deposit: f0, block: f1, info: f2 }, cur))
}

pub(crate) fn decode_type_632<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (&'a [u8], u64)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_633), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_633(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_633), tail))
}

pub(crate) fn decode_type_633<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((&'a [u8], u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_15(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_634<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::UsageTracker, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::UsageTracker { last_epoch: f0, used_space: f1 }, cur))
}

pub(crate) fn decode_type_636<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CommitBurnParameters, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_6(cur, child)?;
    let (f4, cur) = decode_type_43(cur, child)?;
    let (f5, cur) = decode_type_59(cur, child)?;
    let (f6, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::CommitBurnParameters {
            enabled: f0,
            burn: f1,
            min_burn: f2,
            max_burn: f3,
            half_life: f4,
            increase_mult: f5,
            last_update_block: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_637<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CommitmentsError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::CommitmentsError::TooManyFieldsInCommitmentInfo, rest)),
        1 => Ok((crate::types::CommitmentsError::AccountNotAllowedCommit, rest)),
        2 => Ok((crate::types::CommitmentsError::SpaceLimitExceeded, rest)),
        3 => Ok((crate::types::CommitmentsError::UnexpectedUnreserveLeftover, rest)),
        4 => Ok((crate::types::CommitmentsError::TimelockRevealFailedNotAllowed, rest)),
        5 => Ok((crate::types::CommitmentsError::MechanismDoesNotExist, rest)),
        6 => Ok((crate::types::CommitmentsError::AccountNotAuthorized, rest)),
        7 => Ok((crate::types::CommitmentsError::BurnPriceLimitExceeded, rest)),
        8 => Ok((crate::types::CommitmentsError::FreeCommitmentDisabled, rest)),
        9 => Ok((crate::types::CommitmentsError::ChannelMigrationPending, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_638<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::PqAuthorityRegistration<'a>>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_640(input, child)
}

pub(crate) fn decode_type_639<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PqAuthorityRegistration<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_36(cur, child)?;
    let (f2, cur) = decode_type_36(cur, child)?;
    Ok((crate::types::PqAuthorityRegistration { account: f0, aura: f1, grandpa: f2 }, cur))
}

pub(crate) fn decode_type_640<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::types::PqAuthorityRegistration<'a>>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_639), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_639(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_639), tail))
}

pub(crate) fn decode_type_641<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((Option<crate::types::Slot>, Option<u64>), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_642(cur, child)?;
    let (e1, cur) = decode_type_202(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_642<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::Slot>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_99(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_643<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (
            crate::types::Slot,
            crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, crate::types::AccountId32)>,
        ),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_99(cur, child)?;
    let (e1, cur) = decode_type_644(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_644<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, crate::types::AccountId32)>,
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_646(input, child)
}

pub(crate) fn decode_type_645<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::PqAuthorityId<'a>, crate::types::AccountId32), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_36(cur, child)?;
    let (e1, cur) = decode_type_0(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_646<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, crate::types::AccountId32)>,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_645), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_645(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_645), tail))
}

pub(crate) fn decode_type_647<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((u32, crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>, bool), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_4(cur, child)?;
    let (e1, cur) = decode_type_34(cur, child)?;
    let (e2, cur) = decode_type_10(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_648<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AdminUtilsError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::AdminUtilsError::SubnetDoesNotExist, rest)),
        1 => Ok((crate::types::AdminUtilsError::MaxValidatorsLargerThanMaxUIds, rest)),
        2 => Ok((crate::types::AdminUtilsError::MaxAllowedUIdsLessThanCurrentUIds, rest)),
        3 => Ok((crate::types::AdminUtilsError::BondsMovingAverageMaxReached, rest)),
        4 => Ok((crate::types::AdminUtilsError::NegativeSigmoidSteepness, rest)),
        5 => Ok((crate::types::AdminUtilsError::ValueNotInBounds, rest)),
        6 => Ok((crate::types::AdminUtilsError::MinAllowedUidsGreaterThanCurrentUids, rest)),
        7 => Ok((crate::types::AdminUtilsError::MinAllowedUidsGreaterThanMaxAllowedUids, rest)),
        8 => Ok((crate::types::AdminUtilsError::MaxAllowedUidsLessThanMinAllowedUids, rest)),
        9 => Ok((
            crate::types::AdminUtilsError::MaxAllowedUidsGreaterThanDefaultMaxAllowedUids,
            rest,
        )),
        10 => Ok((crate::types::AdminUtilsError::InvalidValue, rest)),
        11 => Ok((crate::types::AdminUtilsError::NotPermittedOnRootSubnet, rest)),
        12 => Ok((crate::types::AdminUtilsError::PowRegistrationDisabled, rest)),
        13 => Ok((crate::types::AdminUtilsError::Deprecated, rest)),
        14 => Ok((crate::types::AdminUtilsError::CollateralLockShareTooHigh, rest)),
        15 => Ok((crate::types::AdminUtilsError::CollateralDrainRatioOutOfBounds, rest)),
        16 => Ok((crate::types::AdminUtilsError::GrandpaChangeDelayMustBeZero, rest)),
        17 => Ok((crate::types::AdminUtilsError::InvalidPqProofOfPossession, rest)),
        18 => Ok((crate::types::AdminUtilsError::IncompletePqAuthoritySet, rest)),
        19 => Ok((crate::types::AdminUtilsError::DuplicatePqAuthority, rest)),
        20 => Ok((crate::types::AdminUtilsError::PqConsensusAlreadyActivated, rest)),
        21 => Ok((crate::types::AdminUtilsError::PqAuraSlotNotInFuture, rest)),
        22 => Ok((crate::types::AdminUtilsError::PqGrandpaSignalNotInFuture, rest)),
        23 => Ok((crate::types::AdminUtilsError::PqConsensusChangeAlreadySignaled, rest)),
        24 => Ok((crate::types::AdminUtilsError::PqConsensusAuthorityChangeForbidden, rest)),
        25 => Ok((crate::types::AdminUtilsError::PqGrandpaSetIdOverflow, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_650<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SafeModeError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SafeModeError::Entered, rest)),
        1 => Ok((crate::types::SafeModeError::Exited, rest)),
        2 => Ok((crate::types::SafeModeError::NotConfigured, rest)),
        3 => Ok((crate::types::SafeModeError::NoDeposit, rest)),
        4 => Ok((crate::types::SafeModeError::AlreadyDeposited, rest)),
        5 => Ok((crate::types::SafeModeError::CannotReleaseYet, rest)),
        6 => Ok((crate::types::SafeModeError::CurrencyError, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_651<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (
            crate::types::TransactionV3View<'a>,
            crate::types::TransactionStatus<'a>,
            crate::types::ReceiptV4<'a>,
        ),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_370(cur, child)?;
    let (e1, cur) = decode_type_652(cur, child)?;
    let (e2, cur) = decode_type_657(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_652<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionStatus<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_14(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_55(cur, child)?;
    let (f3, cur) = decode_type_653(cur, child)?;
    let (f4, cur) = decode_type_653(cur, child)?;
    let (f5, cur) = decode_type_654(cur, child)?;
    let (f6, cur) = decode_type_655(cur, child)?;
    Ok((
        crate::types::TransactionStatus {
            transaction_hash: f0,
            transaction_index: f1,
            from: f2,
            to: f3,
            contract_address: f4,
            logs: f5,
            logs_bloom: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_653<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::H160>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_55(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_654<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::Log<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_112), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_112(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_112), tail))
}

pub(crate) fn decode_type_655<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Bloom, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_656(cur, child)?;
    Ok((crate::types::Bloom(f0), cur))
}

pub(crate) fn decode_type_656<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u8; 256], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    crate::codec::take_chunk::<256>(input)
}

pub(crate) fn decode_type_657<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ReceiptV4<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_658(cur, child)?;
            Ok((crate::types::ReceiptV4::Legacy(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_658(cur, child)?;
            Ok((crate::types::ReceiptV4::Eip2930(f0), cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_658(cur, child)?;
            Ok((crate::types::ReceiptV4::Eip1559(f0), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_658(cur, child)?;
            Ok((crate::types::ReceiptV4::Eip7702(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_658<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Eip658ReceiptData<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    let (f2, cur) = decode_type_655(cur, child)?;
    let (f3, cur) = decode_type_654(cur, child)?;
    Ok((
        crate::types::Eip658ReceiptData { status_code: f0, used_gas: f1, logs_bloom: f2, logs: f3 },
        cur,
    ))
}

pub(crate) fn decode_type_659<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EthereumBlock<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_660(cur, child)?;
    let (f1, cur) = decode_type_662(cur, child)?;
    let (f2, cur) = decode_type_663(cur, child)?;
    Ok((crate::types::EthereumBlock { header: f0, transactions: f1, ommers: f2 }, cur))
}

pub(crate) fn decode_type_660<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EthereumHeader<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_14(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    let (f2, cur) = decode_type_55(cur, child)?;
    let (f3, cur) = decode_type_14(cur, child)?;
    let (f4, cur) = decode_type_14(cur, child)?;
    let (f5, cur) = decode_type_14(cur, child)?;
    let (f6, cur) = decode_type_655(cur, child)?;
    let (f7, cur) = decode_type_114(cur, child)?;
    let (f8, cur) = decode_type_114(cur, child)?;
    let (f9, cur) = decode_type_114(cur, child)?;
    let (f10, cur) = decode_type_114(cur, child)?;
    let (f11, cur) = decode_type_7(cur, child)?;
    let (f12, cur) = decode_type_15(cur, child)?;
    let (f13, cur) = decode_type_14(cur, child)?;
    let (f14, cur) = decode_type_661(cur, child)?;
    Ok((
        crate::types::EthereumHeader {
            parent_hash: f0,
            ommers_hash: f1,
            beneficiary: f2,
            state_root: f3,
            transactions_root: f4,
            receipts_root: f5,
            logs_bloom: f6,
            difficulty: f7,
            number: f8,
            gas_limit: f9,
            gas_used: f10,
            timestamp: f11,
            extra_data: f12,
            mix_hash: f13,
            nonce: f14,
        },
        cur,
    ))
}

pub(crate) fn decode_type_661<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::H64, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_160(cur, child)?;
    Ok((crate::types::H64(f0), cur))
}

pub(crate) fn decode_type_662<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::TransactionV3View<'a>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_370), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_370(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_370), tail))
}

pub(crate) fn decode_type_663<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::EthereumHeader<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_660), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_660(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_660), tail))
}

pub(crate) fn decode_type_664<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ReceiptV4<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_657), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_657(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_657), tail))
}

pub(crate) fn decode_type_665<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_652), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_652(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_652), tail))
}

pub(crate) fn decode_type_666<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EthereumError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::EthereumError::InvalidSignature, rest)),
        1 => Ok((crate::types::EthereumError::PreLogExists, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_667<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CodeMetadata, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    Ok((crate::types::CodeMetadata { size: f0, hash: f1 }, cur))
}

pub(crate) fn decode_type_669<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EvmError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::EvmError::BalanceLow, rest)),
        1 => Ok((crate::types::EvmError::FeeOverflow, rest)),
        2 => Ok((crate::types::EvmError::PaymentOverflow, rest)),
        3 => Ok((crate::types::EvmError::WithdrawFailed, rest)),
        4 => Ok((crate::types::EvmError::GasPriceTooLow, rest)),
        5 => Ok((crate::types::EvmError::InvalidNonce, rest)),
        6 => Ok((crate::types::EvmError::GasLimitTooLow, rest)),
        7 => Ok((crate::types::EvmError::GasLimitTooHigh, rest)),
        8 => Ok((crate::types::EvmError::InvalidChainId, rest)),
        9 => Ok((crate::types::EvmError::InvalidSignature, rest)),
        10 => Ok((crate::types::EvmError::Reentrancy, rest)),
        11 => Ok((crate::types::EvmError::TransactionMustComeFromEoa, rest)),
        12 => Ok((crate::types::EvmError::Undefined, rest)),
        13 => Ok((crate::types::EvmError::NotAllowed, rest)),
        14 => Ok((crate::types::EvmError::CreateOriginNotAllowed, rest)),
        15 => Ok((crate::types::EvmError::AuthorizationListTooLarge, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_670<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DrandError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::DrandError::NoneValue, rest)),
        1 => Ok((crate::types::DrandError::StorageOverflow, rest)),
        2 => Ok((crate::types::DrandError::DrandConnectionFailure, rest)),
        3 => Ok((crate::types::DrandError::UnverifiedPulse, rest)),
        4 => Ok((crate::types::DrandError::InvalidRoundNumber, rest)),
        5 => Ok((crate::types::DrandError::PulseVerificationError, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_671<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CrowdloanInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_0(cur, child)?;
    let (f6, cur) = decode_type_6(cur, child)?;
    let (f7, cur) = decode_type_81(cur, child)?;
    let (f8, cur) = decode_type_672(cur, child)?;
    let (f9, cur) = decode_type_10(cur, child)?;
    let (f10, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::CrowdloanInfo {
            creator: f0,
            deposit: f1,
            min_contribution: f2,
            end: f3,
            cap: f4,
            funds_account: f5,
            raised: f6,
            target_address: f7,
            call: f8,
            finalized: f9,
            contributors_count: f10,
        },
        cur,
    ))
}

pub(crate) fn decode_type_672<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::Bounded<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_611(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_673<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CrowdloanError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::CrowdloanError::DepositTooLow, rest)),
        1 => Ok((crate::types::CrowdloanError::CapTooLow, rest)),
        2 => Ok((crate::types::CrowdloanError::MinimumContributionTooLow, rest)),
        3 => Ok((crate::types::CrowdloanError::CannotEndInPast, rest)),
        4 => Ok((crate::types::CrowdloanError::BlockDurationTooShort, rest)),
        5 => Ok((crate::types::CrowdloanError::BlockDurationTooLong, rest)),
        6 => Ok((crate::types::CrowdloanError::InsufficientBalance, rest)),
        7 => Ok((crate::types::CrowdloanError::Overflow, rest)),
        8 => Ok((crate::types::CrowdloanError::InvalidCrowdloanId, rest)),
        9 => Ok((crate::types::CrowdloanError::CapRaised, rest)),
        10 => Ok((crate::types::CrowdloanError::ContributionPeriodEnded, rest)),
        11 => Ok((crate::types::CrowdloanError::ContributionTooLow, rest)),
        12 => Ok((crate::types::CrowdloanError::InvalidOrigin, rest)),
        13 => Ok((crate::types::CrowdloanError::AlreadyFinalized, rest)),
        14 => Ok((crate::types::CrowdloanError::AlreadyFinalizing, rest)),
        15 => Ok((crate::types::CrowdloanError::ContributionPeriodNotEnded, rest)),
        16 => Ok((crate::types::CrowdloanError::NoContribution, rest)),
        17 => Ok((crate::types::CrowdloanError::CapNotRaised, rest)),
        18 => Ok((crate::types::CrowdloanError::Underflow, rest)),
        19 => Ok((crate::types::CrowdloanError::CallUnavailable, rest)),
        20 => Ok((crate::types::CrowdloanError::NotReadyToDissolve, rest)),
        21 => Ok((crate::types::CrowdloanError::DepositCannotBeWithdrawn, rest)),
        22 => Ok((crate::types::CrowdloanError::MaxContributorsReached, rest)),
        23 => Ok((crate::types::CrowdloanError::InvalidFinalizationConfig, rest)),
        24 => Ok((crate::types::CrowdloanError::MaxContributionReached, rest)),
        25 => Ok((crate::types::CrowdloanError::MaximumContributionTooLow, rest)),
        26 => Ok((crate::types::CrowdloanError::MinimumContributionTooHigh, rest)),
        27 => Ok((crate::types::CrowdloanError::FundsNotSettled, rest)),
        28 => Ok((crate::types::CrowdloanError::FinalizationCallNotAllowed, rest)),
        29 => Ok((crate::types::CrowdloanError::CallWeightExceeded, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_674<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Balancer, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_675(cur, child)?;
    Ok((crate::types::Balancer { quote: f0 }, cur))
}

pub(crate) fn decode_type_675<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Perquintill, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::Perquintill(f0), cur))
}

pub(crate) fn decode_type_676<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NonZeroU64, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::NonZeroU64(f0), cur))
}

pub(crate) fn decode_type_677<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubtensorSwapError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::SubtensorSwapError::FeeRateTooHigh, rest)),
        1 => Ok((crate::types::SubtensorSwapError::InsufficientInputAmount, rest)),
        2 => Ok((crate::types::SubtensorSwapError::InsufficientLiquidity, rest)),
        3 => Ok((crate::types::SubtensorSwapError::PriceLimitExceeded, rest)),
        4 => Ok((crate::types::SubtensorSwapError::InsufficientBalance, rest)),
        5 => Ok((crate::types::SubtensorSwapError::InvalidTickRange, rest)),
        6 => Ok((crate::types::SubtensorSwapError::InvalidLiquidityValue, rest)),
        7 => Ok((crate::types::SubtensorSwapError::ReservesTooLow, rest)),
        8 => Ok((crate::types::SubtensorSwapError::MechanismDoesNotExist, rest)),
        9 => Ok((crate::types::SubtensorSwapError::SubtokenDisabled, rest)),
        10 => Ok((crate::types::SubtensorSwapError::ReservesOutOfBalance, rest)),
        11 => Ok((crate::types::SubtensorSwapError::SwapInputTooLarge, rest)),
        12 => Ok((crate::types::SubtensorSwapError::Deprecated, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_678<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_15(input, child)
}

pub(crate) fn decode_type_679<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CodeInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_182(cur, child)?;
    let (f2, cur) = decode_type_13(cur, child)?;
    let (f3, cur) = decode_type_415(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::CodeInfo {
            owner: f0,
            deposit: f1,
            refcount: f2,
            determinism: f3,
            code_len: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_680<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_612(cur, child)?;
    let (f1, cur) = decode_type_14(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_6(cur, child)?;
    let (f6, cur) = decode_type_6(cur, child)?;
    let (f7, cur) = decode_type_681(cur, child)?;
    Ok((
        crate::types::ContractInfo {
            trie_id: f0,
            code_hash: f1,
            storage_bytes: f2,
            storage_items: f3,
            storage_byte_deposit: f4,
            storage_item_deposit: f5,
            storage_base_deposit: f6,
            delegate_dependencies: f7,
        },
        cur,
    ))
}

pub(crate) fn decode_type_681<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::H256, crate::types::TaoBalance)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_682(input, child)
}

pub(crate) fn decode_type_682<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::H256, crate::types::TaoBalance)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_683(input, child)
}

pub(crate) fn decode_type_683<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::H256, crate::types::TaoBalance)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_684), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_684(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_684), tail))
}

pub(crate) fn decode_type_684<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::H256, crate::types::TaoBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_14(cur, child)?;
    let (e1, cur) = decode_type_6(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_685<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DeletionQueueManager, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::DeletionQueueManager { insert_counter: f0, delete_counter: f1 }, cur))
}

pub(crate) fn decode_type_686<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Schedule, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_687(cur, child)?;
    let (f1, cur) = decode_type_688(cur, child)?;
    Ok((crate::types::Schedule { limits: f0, instruction_weights: f1 }, cur))
}

pub(crate) fn decode_type_687<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Limits, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_4(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    let (f5, cur) = decode_type_4(cur, child)?;
    let (f6, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::Limits {
            event_topics: f0,
            memory_pages: f1,
            subject_len: f2,
            payload_len: f3,
            runtime_memory: f4,
            validator_runtime_memory: f5,
            event_ref_time: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_688<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::InstructionWeights, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::InstructionWeights { base: f0 }, cur))
}

pub(crate) fn decode_type_689<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((), &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(((), input))
}

pub(crate) fn decode_type_696<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ApiVersion, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_43(cur, child)?;
    Ok((crate::types::ApiVersion(f0), cur))
}

pub(crate) fn decode_type_697<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractsError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ContractsError::InvalidSchedule, rest)),
        1 => Ok((crate::types::ContractsError::InvalidCallFlags, rest)),
        2 => Ok((crate::types::ContractsError::OutOfGas, rest)),
        3 => Ok((crate::types::ContractsError::OutputBufferTooSmall, rest)),
        4 => Ok((crate::types::ContractsError::TransferFailed, rest)),
        5 => Ok((crate::types::ContractsError::MaxCallDepthReached, rest)),
        6 => Ok((crate::types::ContractsError::ContractNotFound, rest)),
        7 => Ok((crate::types::ContractsError::CodeTooLarge, rest)),
        8 => Ok((crate::types::ContractsError::CodeNotFound, rest)),
        9 => Ok((crate::types::ContractsError::CodeInfoNotFound, rest)),
        10 => Ok((crate::types::ContractsError::OutOfBounds, rest)),
        11 => Ok((crate::types::ContractsError::DecodingFailed, rest)),
        12 => Ok((crate::types::ContractsError::ContractTrapped, rest)),
        13 => Ok((crate::types::ContractsError::ValueTooLarge, rest)),
        14 => Ok((crate::types::ContractsError::TerminatedWhileReentrant, rest)),
        15 => Ok((crate::types::ContractsError::InputForwarded, rest)),
        16 => Ok((crate::types::ContractsError::RandomSubjectTooLong, rest)),
        17 => Ok((crate::types::ContractsError::TooManyTopics, rest)),
        18 => Ok((crate::types::ContractsError::NoChainExtension, rest)),
        19 => Ok((crate::types::ContractsError::XcmDecodeFailed, rest)),
        20 => Ok((crate::types::ContractsError::DuplicateContract, rest)),
        21 => Ok((crate::types::ContractsError::TerminatedInConstructor, rest)),
        22 => Ok((crate::types::ContractsError::ReentranceDenied, rest)),
        23 => Ok((crate::types::ContractsError::StateChangeDenied, rest)),
        24 => Ok((crate::types::ContractsError::StorageDepositNotEnoughFunds, rest)),
        25 => Ok((crate::types::ContractsError::StorageDepositLimitExhausted, rest)),
        26 => Ok((crate::types::ContractsError::CodeInUse, rest)),
        27 => Ok((crate::types::ContractsError::ContractReverted, rest)),
        28 => Ok((crate::types::ContractsError::CodeRejected, rest)),
        29 => Ok((crate::types::ContractsError::Indeterministic, rest)),
        30 => Ok((crate::types::ContractsError::MigrationInProgress, rest)),
        31 => Ok((crate::types::ContractsError::NoMigrationPerformed, rest)),
        32 => Ok((crate::types::ContractsError::MaxDelegateDependenciesReached, rest)),
        33 => Ok((crate::types::ContractsError::DelegateDependencyNotFound, rest)),
        34 => Ok((crate::types::ContractsError::DelegateDependencyAlreadyExists, rest)),
        35 => Ok((crate::types::ContractsError::CannotAddSelfAsDelegateDependency, rest)),
        36 => Ok((crate::types::ContractsError::OutOfTransientStorage, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_698<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PendingExtrinsic<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_419(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::PendingExtrinsic { who: f0, encrypted_call: f1, submitted_at: f2 }, cur))
}

pub(crate) fn decode_type_699<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ShieldError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ShieldError::BadEncKeyLen, rest)),
        1 => Ok((crate::types::ShieldError::Unreachable, rest)),
        2 => Ok((crate::types::ShieldError::TooManyPendingExtrinsics, rest)),
        3 => Ok((crate::types::ShieldError::WeightExceedsAbsoluteMax, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_700<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OrderStatus, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::OrderStatus::Fulfilled, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_7(cur, child)?;
            Ok((crate::types::OrderStatus::PartiallyFilled(f0), cur))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::OrderStatus::Cancelled, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_701<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AccountOrderApprovals<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_202(cur, child)?;
    let (f1, cur) = decode_type_702(cur, child)?;
    Ok((crate::types::AccountOrderApprovals { highest_nonce: f0, orders: f1 }, cur))
}

pub(crate) fn decode_type_702<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u64, crate::types::OrderApproval)>, &'a [u8]), DecodeError>
{
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_705(input, child)
}

pub(crate) fn decode_type_703<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OrderApproval, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_14(cur, child)?;
    let (f1, cur) = decode_type_171(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_704(cur, child)?;
    Ok((crate::types::OrderApproval { id: f0, commitment: f1, expiry: f2, status: f3 }, cur))
}

pub(crate) fn decode_type_704<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::OrderStatus>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_700(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_705<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u64, crate::types::OrderApproval)>, &'a [u8]), DecodeError>
{
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_706(input, child)
}

pub(crate) fn decode_type_706<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (u64, crate::types::OrderApproval)>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_707), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_707(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_707), tail))
}

pub(crate) fn decode_type_707<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u64, crate::types::OrderApproval), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_7(cur, child)?;
    let (e1, cur) = decode_type_703(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_708<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LinkedOutput, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_128(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::LinkedOutput { signer: f0, asset: f1, total: f2, expires_at: f3 }, cur))
}

pub(crate) fn decode_type_709<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LimitOrdersError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::LimitOrdersError::InvalidSignature, rest)),
        1 => Ok((crate::types::LimitOrdersError::OrderAlreadyProcessed, rest)),
        2 => Ok((crate::types::LimitOrdersError::OrderCancelled, rest)),
        3 => Ok((crate::types::LimitOrdersError::OrderExpired, rest)),
        4 => Ok((crate::types::LimitOrdersError::PriceConditionNotMet, rest)),
        5 => Ok((crate::types::LimitOrdersError::Unauthorized, rest)),
        6 => Ok((crate::types::LimitOrdersError::SwapReturnedZero, rest)),
        7 => Ok((crate::types::LimitOrdersError::RootNetUidNotAllowed, rest)),
        8 => Ok((crate::types::LimitOrdersError::OrderNetUidMismatch, rest)),
        9 => Ok((crate::types::LimitOrdersError::LimitOrdersDisabled, rest)),
        10 => Ok((crate::types::LimitOrdersError::RelayerMissMatch, rest)),
        11 => Ok((crate::types::LimitOrdersError::PartialFillsNotEnabled, rest)),
        12 => Ok((crate::types::LimitOrdersError::IncorrectPartialFillAmount, rest)),
        13 => Ok((crate::types::LimitOrdersError::RelayerRequiredForPartialFill, rest)),
        14 => Ok((crate::types::LimitOrdersError::ChainIdMismatch, rest)),
        15 => Ok((crate::types::LimitOrdersError::PalletHotkeyNotRegistered, rest)),
        16 => Ok((crate::types::LimitOrdersError::ArithmeticOverflow, rest)),
        17 => Ok((crate::types::LimitOrdersError::DuplicateOrderInBatch, rest)),
        18 => Ok((crate::types::LimitOrdersError::ZeroShareInBatch, rest)),
        19 => Ok((crate::types::LimitOrdersError::NoLinkedOutput, rest)),
        20 => Ok((crate::types::LimitOrdersError::LinkedOutputSignerMismatch, rest)),
        21 => Ok((crate::types::LimitOrdersError::LinkedOutputAssetMismatch, rest)),
        22 => Ok((crate::types::LimitOrdersError::LinkedOutputExpired, rest)),
        23 => Ok((crate::types::LimitOrdersError::LinkedAmountResolvedToZero, rest)),
        24 => Ok((crate::types::LimitOrdersError::PartialFillNotSupportedForLinkedAmount, rest)),
        25 => Ok((crate::types::LimitOrdersError::PartialFillNotSupportedForProvider, rest)),
        26 => Ok((crate::types::LimitOrdersError::LinkedOutputNotPrunable, rest)),
        27 => Ok((crate::types::LimitOrdersError::OrderSignerFrozen, rest)),
        28 => Ok((crate::types::LimitOrdersError::OrderNonceUsed, rest)),
        29 => Ok((crate::types::LimitOrdersError::OrderNotApproved, rest)),
        30 => Ok((crate::types::LimitOrdersError::OrderBatchTooLarge, rest)),
        31 => Ok((crate::types::LimitOrdersError::InvalidAuthorizationMode, rest)),
        32 => Ok((crate::types::LimitOrdersError::TooManyApprovedOrders, rest)),
        33 => Ok((crate::types::LimitOrdersError::OrderAccountMissing, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_710<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AccountRecord, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_436(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_1(cur, child)?;
    Ok((crate::types::AccountRecord { descriptor: f0, generation: f1, commitment: f2 }, cur))
}

pub(crate) fn decode_type_711<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MlDsaAccountRecord, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_437(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_171(cur, child)?;
    Ok((crate::types::MlDsaAccountRecord { descriptor: f0, generation: f1, commitment: f2 }, cur))
}

pub(crate) fn decode_type_712<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DerivedAuthorityRecord<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_438(cur, child)?;
    let (f1, cur) = decode_type_439(cur, child)?;
    let (f2, cur) = decode_type_2(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::DerivedAuthorityRecord {
            descriptor: f0,
            pq_dependencies: f1,
            depth: f2,
            nodes: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_713<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((u8, Option<crate::types::AccountId32>, bool), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_2(cur, child)?;
    let (e1, cur) = decode_type_81(cur, child)?;
    let (e2, cur) = decode_type_10(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_714<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::HashedAccountsError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::HashedAccountsError::Disabled, rest)),
        1 => Ok((crate::types::HashedAccountsError::UnsupportedDescriptor, rest)),
        2 => Ok((crate::types::HashedAccountsError::DescriptorMismatch, rest)),
        3 => Ok((crate::types::HashedAccountsError::NotRegistered, rest)),
        4 => Ok((crate::types::HashedAccountsError::WrongGeneration, rest)),
        5 => Ok((crate::types::HashedAccountsError::WrongCommitment, rest)),
        6 => Ok((crate::types::HashedAccountsError::InvalidNextCommitment, rest)),
        7 => Ok((crate::types::HashedAccountsError::GenerationExhausted, rest)),
        8 => Ok((crate::types::HashedAccountsError::InvalidSignature, rest)),
        9 => Ok((crate::types::HashedAccountsError::AliasCollision, rest)),
        10 => Ok((crate::types::HashedAccountsError::AuthenticationKindConflict, rest)),
        11 => Ok((crate::types::HashedAccountsError::InvalidDerivedAuthority, rest)),
        12 => Ok((crate::types::HashedAccountsError::DerivedAuthorityTooComplex, rest)),
        13 => Ok((crate::types::HashedAccountsError::RegistrationDepositTooHigh, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_715<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BoundPqKey<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_131(cur, child)?;
    let (f1, cur) = decode_type_400(cur, child)?;
    Ok((crate::types::BoundPqKey { scheme: f0, public: f1 }, cur))
}

pub(crate) fn decode_type_716<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::H160IndexProgress, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_653(cur, child)?;
            Ok((crate::types::H160IndexProgress::Revealed(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_653(cur, child)?;
            Ok((crate::types::H160IndexProgress::Rotating(f0), cur))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::H160IndexProgress::Complete, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_717<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PqKeysError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::PqKeysError::AlreadyBound, rest)),
        1 => Ok((crate::types::PqKeysError::MigrationLimitReached, rest)),
        2 => Ok((crate::types::PqKeysError::InvalidMigrationProof, rest)),
        3 => Ok((crate::types::PqKeysError::InvalidPublicKey, rest)),
        4 => Ok((crate::types::PqKeysError::InvalidPqSignature, rest)),
        5 => Ok((crate::types::PqKeysError::EcFrozen, rest)),
        6 => Ok((crate::types::PqKeysError::InvalidEthereumSignature, rest)),
        7 => Ok((crate::types::PqKeysError::IncompatibleEvmMapping, rest)),
        8 => Ok((crate::types::PqKeysError::UnboundH160, rest)),
        9 => Ok((crate::types::PqKeysError::UnsupportedKeyAlgorithm, rest)),
        10 => Ok((crate::types::PqKeysError::InvalidKeyCommitment, rest)),
        11 => Ok((crate::types::PqKeysError::CommitmentMismatch, rest)),
        12 => Ok((crate::types::PqKeysError::RepeatedRollingCommitment, rest)),
        13 => Ok((crate::types::PqKeysError::RollingSignatureNotPrepared, rest)),
        14 => Ok((crate::types::PqKeysError::RevealAlreadyBound, rest)),
        15 => Ok((crate::types::PqKeysError::BindingNotAllowed, rest)),
        16 => Ok((crate::types::PqKeysError::AccountStateRequired, rest)),
        17 => Ok((crate::types::PqKeysError::SudoNotPqProtected, rest)),
        18 => Ok((crate::types::PqKeysError::MigrationNotActive, rest)),
        19 => Ok((crate::types::PqKeysError::InvalidRotatingDescriptor, rest)),
        20 => Ok((crate::types::PqKeysError::SudoKeyUnset, rest)),
        21 => Ok((crate::types::PqKeysError::BindingIndexRepairPending, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_718<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Position, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_719(cur, child)?;
    let (f5, cur) = decode_type_4(cur, child)?;
    let (f6, cur) = decode_type_139(cur, child)?;
    let (f7, cur) = decode_type_7(cur, child)?;
    let (f8, cur) = decode_type_202(cur, child)?;
    Ok((
        crate::types::Position {
            q: f0,
            proceeds: f1,
            collateral: f2,
            opened_at: f3,
            accrual: f4,
            charge_by: f5,
            kind: f6,
            lifted_tao: f7,
            interest_base: f8,
        },
        cur,
    ))
}

pub(crate) fn decode_type_719<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Accrual, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_720(cur, child)?;
    let (f1, cur) = decode_type_9(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::Accrual { seen: f0, remainder: f1, due: f2 }, cur))
}

pub(crate) fn decode_type_720<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DebtSums, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_114(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    let (f2, cur) = decode_type_114(cur, child)?;
    Ok((crate::types::DebtSums { base: f0, stretched: f1, capped: f2 }, cur))
}

pub(crate) fn decode_type_721<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ShortRootLock, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::ShortRootLock { hotkey: f0, locked: f1 }, cur))
}

pub(crate) fn decode_type_722<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongPosition, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_0(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    let (f5, cur) = decode_type_723(cur, child)?;
    let (f6, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::LongPosition {
            lifted_tao: f0,
            lifted_alpha: f1,
            collateral: f2,
            hotkey: f3,
            opened_at: f4,
            accrual: f5,
            charge_by: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_723<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongAccrual, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_724(cur, child)?;
    let (f1, cur) = decode_type_9(cur, child)?;
    Ok((crate::types::LongAccrual { seen: f0, remainder: f1 }, cur))
}

pub(crate) fn decode_type_724<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RateSums, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_9(cur, child)?;
    let (f1, cur) = decode_type_9(cur, child)?;
    Ok((crate::types::RateSums { base: f0, cap: f1 }, cur))
}

pub(crate) fn decode_type_725<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, crate::types::LockState), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_514(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_726<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::Side, crate::types::NetUid)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_729(input, child)
}

pub(crate) fn decode_type_727<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::Side, crate::types::NetUid), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_728(cur, child)?;
    let (e1, cur) = decode_type_42(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_728<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Side, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::Side::Short, rest)),
        1 => Ok((crate::types::Side::Long, rest)),
        2 => Ok((crate::types::Side::BuyLong, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_729<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::Side, crate::types::NetUid)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_727), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_727(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_727), tail))
}

pub(crate) fn decode_type_730<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DebtIndex, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_720(cur, child)?;
    let (f1, cur) = decode_type_724(cur, child)?;
    let (f2, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::DebtIndex { sums: f0, rates: f1, at: f2 }, cur))
}

pub(crate) fn decode_type_731<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BlockStartPool, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_59(cur, child)?;
    Ok((crate::types::BlockStartPool { at: f0, tao: f1, alpha: f2, spot: f3 }, cur))
}

pub(crate) fn decode_type_736<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(([u8; 8], [u8; 8]), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_160(cur, child)?;
    let (e1, cur) = decode_type_160(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_737<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LendingError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::LendingError::ShortingDisabled, rest)),
        1 => Ok((crate::types::LendingError::DissolutionInProgress, rest)),
        2 => Ok((crate::types::LendingError::SubnetNotInEmission, rest)),
        3 => Ok((crate::types::LendingError::PositionExists, rest)),
        4 => Ok((crate::types::LendingError::TooManyPositions, rest)),
        5 => Ok((crate::types::LendingError::NoPosition, rest)),
        6 => Ok((crate::types::LendingError::InvalidAmount, rest)),
        7 => Ok((crate::types::LendingError::AlphaSupplyCap, rest)),
        8 => Ok((crate::types::LendingError::SlippageExceeded, rest)),
        9 => Ok((crate::types::LendingError::BelowMinNotional, rest)),
        10 => Ok((crate::types::LendingError::ShortInterestCapExceeded, rest)),
        11 => Ok((crate::types::LendingError::CoverageNotMet, rest)),
        12 => Ok((crate::types::LendingError::InsufficientBalance, rest)),
        13 => Ok((crate::types::LendingError::CloseInsolvent, rest)),
        14 => Ok((crate::types::LendingError::InvalidParams, rest)),
        15 => Ok((crate::types::LendingError::Overflow, rest)),
        16 => Ok((crate::types::LendingError::LongingDisabled, rest)),
        17 => Ok((crate::types::LendingError::LongInterestCapExceeded, rest)),
        18 => Ok((crate::types::LendingError::InsufficientStake, rest)),
        19 => Ok((crate::types::LendingError::BuyLongingDisabled, rest)),
        20 => Ok((crate::types::LendingError::BuyBackUnderfilled, rest)),
        21 => Ok((crate::types::LendingError::StableSubnetNotAllowed, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_738<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExtrinsicInclusionMode, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ExtrinsicInclusionMode::AllExtrinsics, rest)),
        1 => Ok((crate::types::ExtrinsicInclusionMode::OnlyInherents, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_739<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OpaqueMetadata<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    Ok((crate::types::OpaqueMetadata(f0), cur))
}

pub(crate) fn decode_type_740<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::OpaqueMetadata<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_739(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_741<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u32>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_4), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_4(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_4), tail))
}

pub(crate) fn decode_type_742<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        Result<Result<(), crate::types::DispatchError>, crate::types::TransactionValidityError>,
        &'a [u8],
    ),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_48(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_743(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_743<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::TransactionValidityError, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_744(cur, child)?;
            Ok((crate::types::TransactionValidityError::Invalid(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_745(cur, child)?;
            Ok((crate::types::TransactionValidityError::Unknown(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_744<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::InvalidTransaction, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::Call, rest))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::Payment, rest))
        }
        2 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::Future, rest))
        }
        3 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::Stale, rest))
        }
        4 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::BadProof, rest))
        }
        5 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::AncientBirthBlock, rest))
        }
        6 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::ExhaustsResources, rest))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_2(cur, child)?;
            Ok((crate::types::InvalidTransaction::Custom(f0), cur))
        }
        8 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::BadMandatory, rest))
        }
        9 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::MandatoryValidation, rest))
        }
        10 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::BadSigner, rest))
        }
        11 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::IndeterminateImplicit, rest))
        }
        12 => {
            let _ = depth;
            Ok((crate::types::InvalidTransaction::UnknownOrigin, rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_745<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::UnknownTransaction, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::UnknownTransaction::CannotLookup, rest))
        }
        1 => {
            let _ = depth;
            Ok((crate::types::UnknownTransaction::NoUnsignedValidator, rest))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_2(cur, child)?;
            Ok((crate::types::UnknownTransaction::Custom(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_746<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::InherentDataView<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_747(cur, child)?;
    Ok((crate::types::InherentDataView { data: f0 }, cur))
}

pub(crate) fn decode_type_747<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, ([u8; 8], &'a [u8])>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_748(input, child)
}

pub(crate) fn decode_type_748<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, ([u8; 8], &'a [u8])>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_749), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_749(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_749), tail))
}

pub(crate) fn decode_type_749<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(([u8; 8], &'a [u8]), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_160(cur, child)?;
    let (e1, cur) = decode_type_15(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_750<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CheckInherentsResult<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_10(cur, child)?;
    let (f2, cur) = decode_type_746(cur, child)?;
    Ok((crate::types::CheckInherentsResult { okay: f0, fatal_error: f1, errors: f2 }, cur))
}

pub(crate) fn decode_type_751<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Result<(), &'a str>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok((Ok(()), rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_108(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_753<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, &'a str>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_108), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_108(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_108), tail))
}

pub(crate) fn decode_type_755<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::ValidTransaction<'a>, crate::types::TransactionValidityError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_756(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_743(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_756<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ValidTransaction<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_148(cur, child)?;
    let (f2, cur) = decode_type_148(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::ValidTransaction {
            priority: f0,
            requires: f1,
            provides: f2,
            longevity: f3,
            propagate: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_757<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SlotDuration, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::SlotDuration(f0), cur))
}

pub(crate) fn decode_type_758<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AppSr25519Public>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_759), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_759(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_759), tail))
}

pub(crate) fn decode_type_759<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AppSr25519Public, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_1(cur, child)?;
    Ok((crate::types::AppSr25519Public(f0), cur))
}

pub(crate) fn decode_type_760<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Option<(crate::types::Slot, crate::cursor::Cursor<'a, &'a [u8]>)>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_761(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_761<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::Slot, crate::cursor::Cursor<'a, &'a [u8]>), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_99(cur, child)?;
    let (e1, cur) = decode_type_148(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_762<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Option<crate::cursor::Cursor<'a, (&'a [u8], crate::types::KeyTypeId)>>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_763(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_763<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (&'a [u8], crate::types::KeyTypeId)>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_764), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_764(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_764), tail))
}

pub(crate) fn decode_type_764<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((&'a [u8], crate::types::KeyTypeId), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_15(cur, child)?;
    let (e1, cur) = decode_type_765(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_765<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::KeyTypeId, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_19(cur, child)?;
    Ok((crate::types::KeyTypeId(f0), cur))
}

pub(crate) fn decode_type_766<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OpaqueValue<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    Ok((crate::types::OpaqueValue(f0), cur))
}

pub(crate) fn decode_type_767<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<()>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
            Ok((Some(()), rest))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_768<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::OpaqueValue<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_766(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_769<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::RuntimeDispatchInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_25(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::RuntimeDispatchInfo { weight: f0, class: f1, partial_fee: f2 }, cur))
}

pub(crate) fn decode_type_770<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FeeDetails, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_771(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::FeeDetails { inclusion_fee: f0, tip: f1 }, cur))
}

pub(crate) fn decode_type_771<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::InclusionFee>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_772(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_772<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::InclusionFee, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_6(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::InclusionFee { base_fee: f0, len_fee: f1, adjusted_weight_fee: f2 }, cur))
}

pub(crate) fn decode_type_773<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Basic, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_114(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    Ok((crate::types::Basic { balance: f0, nonce: f1 }, cur))
}

pub(crate) fn decode_type_776<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::ExecutionInfoV2Bytes<'a>, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_777(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_777<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExecutionInfoV2Bytes<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_103(cur, child)?;
    let (f1, cur) = decode_type_15(cur, child)?;
    let (f2, cur) = decode_type_778(cur, child)?;
    let (f3, cur) = decode_type_779(cur, child)?;
    let (f4, cur) = decode_type_654(cur, child)?;
    Ok((
        crate::types::ExecutionInfoV2Bytes {
            exit_reason: f0,
            value: f1,
            used_gas: f2,
            weight_info: f3,
            logs: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_778<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::UsedGas, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_114(cur, child)?;
    let (f1, cur) = decode_type_114(cur, child)?;
    Ok((crate::types::UsedGas { standard: f0, effective: f1 }, cur))
}

pub(crate) fn decode_type_779<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::WeightInfo>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_780(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_780<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::WeightInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_202(cur, child)?;
    let (f1, cur) = decode_type_202(cur, child)?;
    let (f2, cur) = decode_type_202(cur, child)?;
    let (f3, cur) = decode_type_202(cur, child)?;
    Ok((
        crate::types::WeightInfo {
            ref_time_limit: f0,
            proof_size_limit: f1,
            ref_time_usage: f2,
            proof_size_usage: f3,
        },
        cur,
    ))
}

pub(crate) fn decode_type_781<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::ExecutionInfoV2H160<'a>, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_782(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_782<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExecutionInfoV2H160<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_103(cur, child)?;
    let (f1, cur) = decode_type_55(cur, child)?;
    let (f2, cur) = decode_type_778(cur, child)?;
    let (f3, cur) = decode_type_779(cur, child)?;
    let (f4, cur) = decode_type_654(cur, child)?;
    Ok((
        crate::types::ExecutionInfoV2H160 {
            exit_reason: f0,
            value: f1,
            used_gas: f2,
            weight_info: f3,
            logs: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_783<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::EthereumBlock<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_659(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_784<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::ReceiptV4<'a>>>, &'a [u8]), DecodeError>
{
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_664(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_785<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Option<crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_665(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_786<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (
            Option<crate::types::EthereumBlock<'a>>,
            Option<crate::cursor::Cursor<'a, crate::types::ReceiptV4<'a>>>,
            Option<crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>>,
        ),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_783(cur, child)?;
    let (e1, cur) = decode_type_784(cur, child)?;
    let (e2, cur) = decode_type_785(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_787<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::Permill>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_116(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_788<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (
            Option<crate::types::EthereumBlock<'a>>,
            Option<crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>>,
        ),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_783(cur, child)?;
    let (e1, cur) = decode_type_785(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_789<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractResultExecReturnValue<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_12(cur, child)?;
    let (f2, cur) = decode_type_793(cur, child)?;
    let (f3, cur) = decode_type_15(cur, child)?;
    let (f4, cur) = decode_type_790(cur, child)?;
    let (f5, cur) = decode_type_794(cur, child)?;
    Ok((
        crate::types::ContractResultExecReturnValue {
            gas_consumed: f0,
            gas_required: f1,
            storage_deposit: f2,
            debug_message: f3,
            result: f4,
            events: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_790<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::ExecReturnValue<'a>, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_791(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_791<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ExecReturnValue<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_792(cur, child)?;
    let (f1, cur) = decode_type_15(cur, child)?;
    Ok((crate::types::ExecReturnValue { flags: f0, data: f1 }, cur))
}

pub(crate) fn decode_type_792<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ReturnFlags, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_4(cur, child)?;
    Ok((crate::types::ReturnFlags { bits: f0 }, cur))
}

pub(crate) fn decode_type_793<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::StorageDeposit, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::StorageDeposit::Refund(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_6(cur, child)?;
            Ok((crate::types::StorageDeposit::Charge(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_794<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::EventRecord<'a>>>, &'a [u8]), DecodeError>
{
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_795(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_795<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::EventRecord<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_21), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_21(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_21), tail))
}

pub(crate) fn decode_type_797<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractResultInstantiateReturnValue<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_12(cur, child)?;
    let (f1, cur) = decode_type_12(cur, child)?;
    let (f2, cur) = decode_type_793(cur, child)?;
    let (f3, cur) = decode_type_15(cur, child)?;
    let (f4, cur) = decode_type_798(cur, child)?;
    let (f5, cur) = decode_type_794(cur, child)?;
    Ok((
        crate::types::ContractResultInstantiateReturnValue {
            gas_consumed: f0,
            gas_required: f1,
            storage_deposit: f2,
            debug_message: f3,
            result: f4,
            events: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_798<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::InstantiateReturnValue<'a>, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_799(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_799<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::InstantiateReturnValue<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_791(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    Ok((crate::types::InstantiateReturnValue { result: f0, account_id: f1 }, cur))
}

pub(crate) fn decode_type_800<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::CodeUploadReturnValue, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_801(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_801<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CodeUploadReturnValue, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_14(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    Ok((crate::types::CodeUploadReturnValue { code_hash: f0, deposit: f1 }, cur))
}

pub(crate) fn decode_type_802<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Result<Option<&'a [u8]>, crate::types::ContractAccessError>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_516(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_803(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_803<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ContractAccessError, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::ContractAccessError::DoesntExist, rest)),
        1 => Ok((crate::types::ContractAccessError::KeyDecodingFailed, rest)),
        2 => Ok((crate::types::ContractAccessError::MigrationInProgress, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_804<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::DelegateInfo<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_805), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_805(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_805), tail))
}

pub(crate) fn decode_type_805<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DelegateInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_806(cur, child)?;
    let (f2, cur) = decode_type_807(cur, child)?;
    let (f3, cur) = decode_type_0(cur, child)?;
    let (f4, cur) = decode_type_53(cur, child)?;
    let (f5, cur) = decode_type_53(cur, child)?;
    let (f6, cur) = decode_type_13(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    Ok((
        crate::types::DelegateInfo {
            delegate_ss58: f0,
            take: f1,
            nominators: f2,
            owner_ss58: f3,
            registrations: f4,
            validator_permits: f5,
            return_per_1000: f6,
            total_daily_return: f7,
        },
        cur,
    ))
}

pub(crate) fn decode_type_806<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PerU16, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u16, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((crate::types::PerU16(raw), rest))
}

pub(crate) fn decode_type_807<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<
            'a,
            (crate::types::AccountId32, crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>),
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_808), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_808(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_808), tail))
}

pub(crate) fn decode_type_808<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::types::AccountId32, crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_809(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_809<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_810), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_810(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_810), tail))
}

pub(crate) fn decode_type_810<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_54(cur, child)?;
    let (e1, cur) = decode_type_13(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_811<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::DelegateInfo<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_805(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_812<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<
            'a,
            (crate::types::DelegateInfo<'a>, (crate::types::NetUid, crate::types::AlphaBalance)),
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_813), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_813(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_813), tail))
}

pub(crate) fn decode_type_813<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (crate::types::DelegateInfo<'a>, (crate::types::NetUid, crate::types::AlphaBalance)),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_805(cur, child)?;
    let (e1, cur) = decode_type_814(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_814<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, crate::types::AlphaBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_54(cur, child)?;
    let (e1, cur) = decode_type_815(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_815<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AlphaBalance, &'a [u8]), DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u64, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((crate::types::AlphaBalance(raw), rest))
}

pub(crate) fn decode_type_816<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::NeuronInfo<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_817), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_817(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_817), tail))
}

pub(crate) fn decode_type_817<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NeuronInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_190(cur, child)?;
    let (f3, cur) = decode_type_54(cur, child)?;
    let (f4, cur) = decode_type_10(cur, child)?;
    let (f5, cur) = decode_type_540(cur, child)?;
    let (f6, cur) = decode_type_543(cur, child)?;
    let (f7, cur) = decode_type_818(cur, child)?;
    let (f8, cur) = decode_type_190(cur, child)?;
    let (f9, cur) = decode_type_815(cur, child)?;
    let (f10, cur) = decode_type_806(cur, child)?;
    let (f11, cur) = decode_type_806(cur, child)?;
    let (f12, cur) = decode_type_806(cur, child)?;
    let (f13, cur) = decode_type_806(cur, child)?;
    let (f14, cur) = decode_type_806(cur, child)?;
    let (f15, cur) = decode_type_13(cur, child)?;
    let (f16, cur) = decode_type_10(cur, child)?;
    let (f17, cur) = decode_type_188(cur, child)?;
    let (f18, cur) = decode_type_188(cur, child)?;
    let (f19, cur) = decode_type_190(cur, child)?;
    Ok((
        crate::types::NeuronInfo {
            hotkey: f0,
            coldkey: f1,
            uid: f2,
            netuid: f3,
            active: f4,
            axon_info: f5,
            prometheus_info: f6,
            stake: f7,
            rank: f8,
            emission: f9,
            incentive: f10,
            consensus: f11,
            trust: f12,
            validator_trust: f13,
            dividends: f14,
            last_update: f15,
            validator_permit: f16,
            weights: f17,
            bonds: f18,
            pruning_score: f19,
        },
        cur,
    ))
}

pub(crate) fn decode_type_818<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::AlphaBalance)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_819), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_819(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_819), tail))
}

pub(crate) fn decode_type_819<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, crate::types::AlphaBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_815(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_820<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::NeuronInfo<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_817(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_821<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::NeuronInfoLite<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_822), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_822(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_822), tail))
}

pub(crate) fn decode_type_822<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::NeuronInfoLite<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_190(cur, child)?;
    let (f3, cur) = decode_type_54(cur, child)?;
    let (f4, cur) = decode_type_10(cur, child)?;
    let (f5, cur) = decode_type_540(cur, child)?;
    let (f6, cur) = decode_type_543(cur, child)?;
    let (f7, cur) = decode_type_818(cur, child)?;
    let (f8, cur) = decode_type_190(cur, child)?;
    let (f9, cur) = decode_type_815(cur, child)?;
    let (f10, cur) = decode_type_806(cur, child)?;
    let (f11, cur) = decode_type_806(cur, child)?;
    let (f12, cur) = decode_type_806(cur, child)?;
    let (f13, cur) = decode_type_806(cur, child)?;
    let (f14, cur) = decode_type_806(cur, child)?;
    let (f15, cur) = decode_type_13(cur, child)?;
    let (f16, cur) = decode_type_10(cur, child)?;
    let (f17, cur) = decode_type_190(cur, child)?;
    Ok((
        crate::types::NeuronInfoLite {
            hotkey: f0,
            coldkey: f1,
            uid: f2,
            netuid: f3,
            active: f4,
            axon_info: f5,
            prometheus_info: f6,
            stake: f7,
            rank: f8,
            emission: f9,
            incentive: f10,
            consensus: f11,
            trust: f12,
            validator_trust: f13,
            dividends: f14,
            last_update: f15,
            validator_permit: f16,
            pruning_score: f17,
        },
        cur,
    ))
}

pub(crate) fn decode_type_823<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::NeuronInfoLite<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_822(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_824<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetInfo<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_825(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_825<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_190(cur, child)?;
    let (f2, cur) = decode_type_190(cur, child)?;
    let (f3, cur) = decode_type_13(cur, child)?;
    let (f4, cur) = decode_type_190(cur, child)?;
    let (f5, cur) = decode_type_190(cur, child)?;
    let (f6, cur) = decode_type_190(cur, child)?;
    let (f7, cur) = decode_type_190(cur, child)?;
    let (f8, cur) = decode_type_190(cur, child)?;
    let (f9, cur) = decode_type_190(cur, child)?;
    let (f10, cur) = decode_type_190(cur, child)?;
    let (f11, cur) = decode_type_13(cur, child)?;
    let (f12, cur) = decode_type_190(cur, child)?;
    let (f13, cur) = decode_type_190(cur, child)?;
    let (f14, cur) = decode_type_826(cur, child)?;
    let (f15, cur) = decode_type_13(cur, child)?;
    let (f16, cur) = decode_type_182(cur, child)?;
    let (f17, cur) = decode_type_0(cur, child)?;
    Ok((
        crate::types::SubnetInfo {
            netuid: f0,
            rho: f1,
            kappa: f2,
            difficulty: f3,
            immunity_period: f4,
            max_allowed_validators: f5,
            min_allowed_weights: f6,
            max_weights_limit: f7,
            scaling_law_power: f8,
            subnetwork_n: f9,
            max_allowed_uids: f10,
            blocks_since_last_step: f11,
            tempo: f12,
            network_modality: f13,
            network_connect: f14,
            emission_values: f15,
            burn: f16,
            owner: f17,
        },
        cur,
    ))
}

pub(crate) fn decode_type_826<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, [u16; 2]>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_827), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_827(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_827), tail))
}

pub(crate) fn decode_type_827<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<([u16; 2], &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_43(cur, child)?;
    let (e1, cur) = decode_type_43(cur, child)?;
    Ok(([e0, e1], cur))
}

pub(crate) fn decode_type_828<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, Option<crate::types::SubnetInfo<'a>>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_824), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_824(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_824), tail))
}

pub(crate) fn decode_type_829<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetInfov2<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_830(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_830<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetInfov2<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_190(cur, child)?;
    let (f2, cur) = decode_type_190(cur, child)?;
    let (f3, cur) = decode_type_13(cur, child)?;
    let (f4, cur) = decode_type_190(cur, child)?;
    let (f5, cur) = decode_type_190(cur, child)?;
    let (f6, cur) = decode_type_190(cur, child)?;
    let (f7, cur) = decode_type_190(cur, child)?;
    let (f8, cur) = decode_type_190(cur, child)?;
    let (f9, cur) = decode_type_190(cur, child)?;
    let (f10, cur) = decode_type_190(cur, child)?;
    let (f11, cur) = decode_type_13(cur, child)?;
    let (f12, cur) = decode_type_190(cur, child)?;
    let (f13, cur) = decode_type_190(cur, child)?;
    let (f14, cur) = decode_type_826(cur, child)?;
    let (f15, cur) = decode_type_13(cur, child)?;
    let (f16, cur) = decode_type_182(cur, child)?;
    let (f17, cur) = decode_type_0(cur, child)?;
    let (f18, cur) = decode_type_70(cur, child)?;
    Ok((
        crate::types::SubnetInfov2 {
            netuid: f0,
            rho: f1,
            kappa: f2,
            difficulty: f3,
            immunity_period: f4,
            max_allowed_validators: f5,
            min_allowed_weights: f6,
            max_weights_limit: f7,
            scaling_law_power: f8,
            subnetwork_n: f9,
            max_allowed_uids: f10,
            blocks_since_last_step: f11,
            tempo: f12,
            network_modality: f13,
            network_connect: f14,
            emission_value: f15,
            burn: f16,
            owner: f17,
            identity: f18,
        },
        cur,
    ))
}

pub(crate) fn decode_type_831<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, Option<crate::types::SubnetInfov2<'a>>>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_829), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_829(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_829), tail))
}

pub(crate) fn decode_type_832<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetHyperparams>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_833(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_833<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetHyperparams, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_190(cur, child)?;
    let (f1, cur) = decode_type_190(cur, child)?;
    let (f2, cur) = decode_type_190(cur, child)?;
    let (f3, cur) = decode_type_190(cur, child)?;
    let (f4, cur) = decode_type_190(cur, child)?;
    let (f5, cur) = decode_type_190(cur, child)?;
    let (f6, cur) = decode_type_13(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_13(cur, child)?;
    let (f9, cur) = decode_type_13(cur, child)?;
    let (f10, cur) = decode_type_190(cur, child)?;
    let (f11, cur) = decode_type_13(cur, child)?;
    let (f12, cur) = decode_type_10(cur, child)?;
    let (f13, cur) = decode_type_190(cur, child)?;
    let (f14, cur) = decode_type_182(cur, child)?;
    let (f15, cur) = decode_type_182(cur, child)?;
    let (f16, cur) = decode_type_13(cur, child)?;
    let (f17, cur) = decode_type_190(cur, child)?;
    let (f18, cur) = decode_type_13(cur, child)?;
    let (f19, cur) = decode_type_190(cur, child)?;
    let (f20, cur) = decode_type_13(cur, child)?;
    let (f21, cur) = decode_type_13(cur, child)?;
    let (f22, cur) = decode_type_13(cur, child)?;
    let (f23, cur) = decode_type_10(cur, child)?;
    let (f24, cur) = decode_type_190(cur, child)?;
    let (f25, cur) = decode_type_190(cur, child)?;
    let (f26, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::SubnetHyperparams {
            rho: f0,
            kappa: f1,
            immunity_period: f2,
            min_allowed_weights: f3,
            max_weights_limit: f4,
            tempo: f5,
            min_difficulty: f6,
            max_difficulty: f7,
            weights_version: f8,
            weights_rate_limit: f9,
            adjustment_interval: f10,
            activity_cutoff: f11,
            registration_allowed: f12,
            target_regs_per_interval: f13,
            min_burn: f14,
            max_burn: f15,
            bonds_moving_avg: f16,
            max_regs_per_block: f17,
            serving_rate_limit: f18,
            max_validators: f19,
            adjustment_alpha: f20,
            difficulty: f21,
            commit_reveal_period: f22,
            commit_reveal_weights_enabled: f23,
            alpha_high: f24,
            alpha_low: f25,
            liquid_alpha_enabled: f26,
        },
        cur,
    ))
}

pub(crate) fn decode_type_834<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetHyperparamsV2>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_835(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_835<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetHyperparamsV2, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_190(cur, child)?;
    let (f1, cur) = decode_type_190(cur, child)?;
    let (f2, cur) = decode_type_190(cur, child)?;
    let (f3, cur) = decode_type_190(cur, child)?;
    let (f4, cur) = decode_type_190(cur, child)?;
    let (f5, cur) = decode_type_190(cur, child)?;
    let (f6, cur) = decode_type_13(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_13(cur, child)?;
    let (f9, cur) = decode_type_13(cur, child)?;
    let (f10, cur) = decode_type_190(cur, child)?;
    let (f11, cur) = decode_type_13(cur, child)?;
    let (f12, cur) = decode_type_10(cur, child)?;
    let (f13, cur) = decode_type_190(cur, child)?;
    let (f14, cur) = decode_type_182(cur, child)?;
    let (f15, cur) = decode_type_182(cur, child)?;
    let (f16, cur) = decode_type_13(cur, child)?;
    let (f17, cur) = decode_type_190(cur, child)?;
    let (f18, cur) = decode_type_13(cur, child)?;
    let (f19, cur) = decode_type_190(cur, child)?;
    let (f20, cur) = decode_type_13(cur, child)?;
    let (f21, cur) = decode_type_13(cur, child)?;
    let (f22, cur) = decode_type_13(cur, child)?;
    let (f23, cur) = decode_type_10(cur, child)?;
    let (f24, cur) = decode_type_190(cur, child)?;
    let (f25, cur) = decode_type_190(cur, child)?;
    let (f26, cur) = decode_type_10(cur, child)?;
    let (f27, cur) = decode_type_836(cur, child)?;
    let (f28, cur) = decode_type_190(cur, child)?;
    let (f29, cur) = decode_type_10(cur, child)?;
    let (f30, cur) = decode_type_10(cur, child)?;
    let (f31, cur) = decode_type_10(cur, child)?;
    let (f32, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::SubnetHyperparamsV2 {
            rho: f0,
            kappa: f1,
            immunity_period: f2,
            min_allowed_weights: f3,
            max_weights_limit: f4,
            tempo: f5,
            min_difficulty: f6,
            max_difficulty: f7,
            weights_version: f8,
            weights_rate_limit: f9,
            adjustment_interval: f10,
            activity_cutoff: f11,
            registration_allowed: f12,
            target_regs_per_interval: f13,
            min_burn: f14,
            max_burn: f15,
            bonds_moving_avg: f16,
            max_regs_per_block: f17,
            serving_rate_limit: f18,
            max_validators: f19,
            adjustment_alpha: f20,
            difficulty: f21,
            commit_reveal_period: f22,
            commit_reveal_weights_enabled: f23,
            alpha_high: f24,
            alpha_low: f25,
            liquid_alpha_enabled: f26,
            alpha_sigmoid_steepness: f27,
            yuma_version: f28,
            subnet_is_active: f29,
            transfers_enabled: f30,
            bonds_reset_enabled: f31,
            user_liquidity_enabled: f32,
        },
        cur,
    ))
}

pub(crate) fn decode_type_836<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FixedI64, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_412(cur, child)?;
    Ok((crate::types::FixedI64 { bits: f0 }, cur))
}

pub(crate) fn decode_type_837<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, Option<crate::types::DynamicInfo<'a>>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_838), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_838(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_838), tail))
}

pub(crate) fn decode_type_838<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::DynamicInfo<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_839(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_839<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::DynamicInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_0(cur, child)?;
    let (f3, cur) = decode_type_840(cur, child)?;
    let (f4, cur) = decode_type_840(cur, child)?;
    let (f5, cur) = decode_type_190(cur, child)?;
    let (f6, cur) = decode_type_13(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_13(cur, child)?;
    let (f9, cur) = decode_type_815(cur, child)?;
    let (f10, cur) = decode_type_815(cur, child)?;
    let (f11, cur) = decode_type_182(cur, child)?;
    let (f12, cur) = decode_type_815(cur, child)?;
    let (f13, cur) = decode_type_815(cur, child)?;
    let (f14, cur) = decode_type_182(cur, child)?;
    let (f15, cur) = decode_type_815(cur, child)?;
    let (f16, cur) = decode_type_182(cur, child)?;
    let (f17, cur) = decode_type_842(cur, child)?;
    let (f18, cur) = decode_type_13(cur, child)?;
    let (f19, cur) = decode_type_70(cur, child)?;
    let (f20, cur) = decode_type_355(cur, child)?;
    Ok((
        crate::types::DynamicInfo {
            netuid: f0,
            owner_hotkey: f1,
            owner_coldkey: f2,
            subnet_name: f3,
            token_symbol: f4,
            tempo: f5,
            last_step: f6,
            blocks_since_last_step: f7,
            emission: f8,
            alpha_in: f9,
            alpha_out: f10,
            tao_in: f11,
            alpha_out_emission: f12,
            alpha_in_emission: f13,
            tao_in_emission: f14,
            pending_alpha_emission: f15,
            pending_root_emission: f16,
            subnet_volume: f17,
            network_registered_at: f18,
            subnet_identity: f19,
            moving_price: f20,
        },
        cur,
    ))
}

pub(crate) fn decode_type_840<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u8>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_841), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_841(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_841), tail))
}

pub(crate) fn decode_type_841<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u8, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u8, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((raw, rest))
}

pub(crate) fn decode_type_842<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(u128, &'a [u8]), DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (raw, rest): (u128, &'a [u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok((raw, rest))
}

pub(crate) fn decode_type_843<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, Option<crate::types::Metagraph<'a>>>, &'a [u8]), DecodeError>
{
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_844), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_844(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_844), tail))
}

pub(crate) fn decode_type_844<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::Metagraph<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_845(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_845<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Metagraph<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_840(cur, child)?;
    let (f2, cur) = decode_type_840(cur, child)?;
    let (f3, cur) = decode_type_70(cur, child)?;
    let (f4, cur) = decode_type_13(cur, child)?;
    let (f5, cur) = decode_type_0(cur, child)?;
    let (f6, cur) = decode_type_0(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_190(cur, child)?;
    let (f9, cur) = decode_type_13(cur, child)?;
    let (f10, cur) = decode_type_13(cur, child)?;
    let (f11, cur) = decode_type_13(cur, child)?;
    let (f12, cur) = decode_type_815(cur, child)?;
    let (f13, cur) = decode_type_815(cur, child)?;
    let (f14, cur) = decode_type_182(cur, child)?;
    let (f15, cur) = decode_type_815(cur, child)?;
    let (f16, cur) = decode_type_815(cur, child)?;
    let (f17, cur) = decode_type_182(cur, child)?;
    let (f18, cur) = decode_type_815(cur, child)?;
    let (f19, cur) = decode_type_182(cur, child)?;
    let (f20, cur) = decode_type_842(cur, child)?;
    let (f21, cur) = decode_type_355(cur, child)?;
    let (f22, cur) = decode_type_190(cur, child)?;
    let (f23, cur) = decode_type_190(cur, child)?;
    let (f24, cur) = decode_type_190(cur, child)?;
    let (f25, cur) = decode_type_190(cur, child)?;
    let (f26, cur) = decode_type_13(cur, child)?;
    let (f27, cur) = decode_type_13(cur, child)?;
    let (f28, cur) = decode_type_13(cur, child)?;
    let (f29, cur) = decode_type_190(cur, child)?;
    let (f30, cur) = decode_type_190(cur, child)?;
    let (f31, cur) = decode_type_190(cur, child)?;
    let (f32, cur) = decode_type_182(cur, child)?;
    let (f33, cur) = decode_type_13(cur, child)?;
    let (f34, cur) = decode_type_10(cur, child)?;
    let (f35, cur) = decode_type_10(cur, child)?;
    let (f36, cur) = decode_type_190(cur, child)?;
    let (f37, cur) = decode_type_13(cur, child)?;
    let (f38, cur) = decode_type_13(cur, child)?;
    let (f39, cur) = decode_type_182(cur, child)?;
    let (f40, cur) = decode_type_182(cur, child)?;
    let (f41, cur) = decode_type_13(cur, child)?;
    let (f42, cur) = decode_type_190(cur, child)?;
    let (f43, cur) = decode_type_190(cur, child)?;
    let (f44, cur) = decode_type_190(cur, child)?;
    let (f45, cur) = decode_type_13(cur, child)?;
    let (f46, cur) = decode_type_10(cur, child)?;
    let (f47, cur) = decode_type_13(cur, child)?;
    let (f48, cur) = decode_type_10(cur, child)?;
    let (f49, cur) = decode_type_190(cur, child)?;
    let (f50, cur) = decode_type_190(cur, child)?;
    let (f51, cur) = decode_type_13(cur, child)?;
    let (f52, cur) = decode_type_183(cur, child)?;
    let (f53, cur) = decode_type_183(cur, child)?;
    let (f54, cur) = decode_type_846(cur, child)?;
    let (f55, cur) = decode_type_848(cur, child)?;
    let (f56, cur) = decode_type_536(cur, child)?;
    let (f57, cur) = decode_type_536(cur, child)?;
    let (f58, cur) = decode_type_849(cur, child)?;
    let (f59, cur) = decode_type_191(cur, child)?;
    let (f60, cur) = decode_type_850(cur, child)?;
    let (f61, cur) = decode_type_851(cur, child)?;
    let (f62, cur) = decode_type_851(cur, child)?;
    let (f63, cur) = decode_type_851(cur, child)?;
    let (f64, cur) = decode_type_851(cur, child)?;
    let (f65, cur) = decode_type_849(cur, child)?;
    let (f66, cur) = decode_type_191(cur, child)?;
    let (f67, cur) = decode_type_850(cur, child)?;
    let (f68, cur) = decode_type_852(cur, child)?;
    let (f69, cur) = decode_type_852(cur, child)?;
    let (f70, cur) = decode_type_853(cur, child)?;
    let (f71, cur) = decode_type_818(cur, child)?;
    let (f72, cur) = decode_type_850(cur, child)?;
    let (f73, cur) = decode_type_850(cur, child)?;
    let (f74, cur) = decode_type_850(cur, child)?;
    Ok((
        crate::types::Metagraph {
            netuid: f0,
            name: f1,
            symbol: f2,
            identity: f3,
            network_registered_at: f4,
            owner_hotkey: f5,
            owner_coldkey: f6,
            block: f7,
            tempo: f8,
            last_step: f9,
            blocks_since_last_step: f10,
            subnet_emission: f11,
            alpha_in: f12,
            alpha_out: f13,
            tao_in: f14,
            alpha_out_emission: f15,
            alpha_in_emission: f16,
            tao_in_emission: f17,
            pending_alpha_emission: f18,
            pending_root_emission: f19,
            subnet_volume: f20,
            moving_price: f21,
            rho: f22,
            kappa: f23,
            min_allowed_weights: f24,
            max_weights_limit: f25,
            weights_version: f26,
            weights_rate_limit: f27,
            activity_cutoff: f28,
            max_validators: f29,
            num_uids: f30,
            max_uids: f31,
            burn: f32,
            difficulty: f33,
            registration_allowed: f34,
            pow_registration_allowed: f35,
            immunity_period: f36,
            min_difficulty: f37,
            max_difficulty: f38,
            min_burn: f39,
            max_burn: f40,
            adjustment_alpha: f41,
            adjustment_interval: f42,
            target_regs_per_interval: f43,
            max_regs_per_block: f44,
            serving_rate_limit: f45,
            commit_reveal_weights_enabled: f46,
            commit_reveal_period: f47,
            liquid_alpha_enabled: f48,
            alpha_high: f49,
            alpha_low: f50,
            bonds_moving_avg: f51,
            hotkeys: f52,
            coldkeys: f53,
            identities: f54,
            axons: f55,
            active: f56,
            validator_permit: f57,
            pruning_score: f58,
            last_update: f59,
            emission: f60,
            dividends: f61,
            incentives: f62,
            consensus: f63,
            trust: f64,
            rank: f65,
            block_at_registration: f66,
            alpha_stake: f67,
            tao_stake: f68,
            total_stake: f69,
            tao_dividends_per_hotkey: f70,
            alpha_dividends_per_hotkey: f71,
            collateral_locked: f72,
            collateral_min: f73,
            collateral_earned: f74,
        },
        cur,
    ))
}

pub(crate) fn decode_type_846<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, Option<crate::types::ChainIdentityV2<'a>>>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_847), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_847(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_847), tail))
}

pub(crate) fn decode_type_847<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::ChainIdentityV2<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_545(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_848<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AxonInfo>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_540), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_540(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_540), tail))
}

pub(crate) fn decode_type_849<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, u16>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_190), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_190(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_190), tail))
}

pub(crate) fn decode_type_850<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::AlphaBalance>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_815), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_815(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_815), tail))
}

pub(crate) fn decode_type_851<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::PerU16>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_806), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_806(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_806), tail))
}

pub(crate) fn decode_type_852<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::TaoBalance>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_182), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_182(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_182), tail))
}

pub(crate) fn decode_type_853<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::TaoBalance)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_854), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_854(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_854), tail))
}

pub(crate) fn decode_type_854<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, crate::types::TaoBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_182(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_855<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetState<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_856(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_856<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetState<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_183(cur, child)?;
    let (f2, cur) = decode_type_183(cur, child)?;
    let (f3, cur) = decode_type_536(cur, child)?;
    let (f4, cur) = decode_type_536(cur, child)?;
    let (f5, cur) = decode_type_849(cur, child)?;
    let (f6, cur) = decode_type_191(cur, child)?;
    let (f7, cur) = decode_type_850(cur, child)?;
    let (f8, cur) = decode_type_851(cur, child)?;
    let (f9, cur) = decode_type_851(cur, child)?;
    let (f10, cur) = decode_type_851(cur, child)?;
    let (f11, cur) = decode_type_851(cur, child)?;
    let (f12, cur) = decode_type_849(cur, child)?;
    let (f13, cur) = decode_type_191(cur, child)?;
    let (f14, cur) = decode_type_850(cur, child)?;
    let (f15, cur) = decode_type_852(cur, child)?;
    let (f16, cur) = decode_type_852(cur, child)?;
    let (f17, cur) = decode_type_857(cur, child)?;
    Ok((
        crate::types::SubnetState {
            netuid: f0,
            hotkeys: f1,
            coldkeys: f2,
            active: f3,
            validator_permit: f4,
            pruning_score: f5,
            last_update: f6,
            emission: f7,
            dividends: f8,
            incentives: f9,
            consensus: f10,
            trust: f11,
            rank: f12,
            block_at_registration: f13,
            alpha_stake: f14,
            tao_stake: f15,
            total_stake: f16,
            emission_history: f17,
        },
        cur,
    ))
}

pub(crate) fn decode_type_857<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, crate::cursor::Cursor<'a, crate::types::AlphaBalance>>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_850), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_850(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_850), tail))
}

pub(crate) fn decode_type_858<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SelectiveMetagraph<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_859(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_859<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SelectiveMetagraph<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_860(cur, child)?;
    let (f2, cur) = decode_type_860(cur, child)?;
    let (f3, cur) = decode_type_861(cur, child)?;
    let (f4, cur) = decode_type_862(cur, child)?;
    let (f5, cur) = decode_type_81(cur, child)?;
    let (f6, cur) = decode_type_81(cur, child)?;
    let (f7, cur) = decode_type_862(cur, child)?;
    let (f8, cur) = decode_type_863(cur, child)?;
    let (f9, cur) = decode_type_862(cur, child)?;
    let (f10, cur) = decode_type_862(cur, child)?;
    let (f11, cur) = decode_type_862(cur, child)?;
    let (f12, cur) = decode_type_864(cur, child)?;
    let (f13, cur) = decode_type_864(cur, child)?;
    let (f14, cur) = decode_type_414(cur, child)?;
    let (f15, cur) = decode_type_864(cur, child)?;
    let (f16, cur) = decode_type_864(cur, child)?;
    let (f17, cur) = decode_type_414(cur, child)?;
    let (f18, cur) = decode_type_864(cur, child)?;
    let (f19, cur) = decode_type_414(cur, child)?;
    let (f20, cur) = decode_type_865(cur, child)?;
    let (f21, cur) = decode_type_866(cur, child)?;
    let (f22, cur) = decode_type_863(cur, child)?;
    let (f23, cur) = decode_type_863(cur, child)?;
    let (f24, cur) = decode_type_863(cur, child)?;
    let (f25, cur) = decode_type_863(cur, child)?;
    let (f26, cur) = decode_type_862(cur, child)?;
    let (f27, cur) = decode_type_862(cur, child)?;
    let (f28, cur) = decode_type_862(cur, child)?;
    let (f29, cur) = decode_type_863(cur, child)?;
    let (f30, cur) = decode_type_863(cur, child)?;
    let (f31, cur) = decode_type_863(cur, child)?;
    let (f32, cur) = decode_type_414(cur, child)?;
    let (f33, cur) = decode_type_862(cur, child)?;
    let (f34, cur) = decode_type_867(cur, child)?;
    let (f35, cur) = decode_type_867(cur, child)?;
    let (f36, cur) = decode_type_863(cur, child)?;
    let (f37, cur) = decode_type_862(cur, child)?;
    let (f38, cur) = decode_type_862(cur, child)?;
    let (f39, cur) = decode_type_414(cur, child)?;
    let (f40, cur) = decode_type_414(cur, child)?;
    let (f41, cur) = decode_type_862(cur, child)?;
    let (f42, cur) = decode_type_863(cur, child)?;
    let (f43, cur) = decode_type_863(cur, child)?;
    let (f44, cur) = decode_type_863(cur, child)?;
    let (f45, cur) = decode_type_862(cur, child)?;
    let (f46, cur) = decode_type_867(cur, child)?;
    let (f47, cur) = decode_type_862(cur, child)?;
    let (f48, cur) = decode_type_867(cur, child)?;
    let (f49, cur) = decode_type_863(cur, child)?;
    let (f50, cur) = decode_type_863(cur, child)?;
    let (f51, cur) = decode_type_862(cur, child)?;
    let (f52, cur) = decode_type_868(cur, child)?;
    let (f53, cur) = decode_type_868(cur, child)?;
    let (f54, cur) = decode_type_869(cur, child)?;
    let (f55, cur) = decode_type_870(cur, child)?;
    let (f56, cur) = decode_type_871(cur, child)?;
    let (f57, cur) = decode_type_871(cur, child)?;
    let (f58, cur) = decode_type_872(cur, child)?;
    let (f59, cur) = decode_type_873(cur, child)?;
    let (f60, cur) = decode_type_874(cur, child)?;
    let (f61, cur) = decode_type_875(cur, child)?;
    let (f62, cur) = decode_type_875(cur, child)?;
    let (f63, cur) = decode_type_875(cur, child)?;
    let (f64, cur) = decode_type_875(cur, child)?;
    let (f65, cur) = decode_type_872(cur, child)?;
    let (f66, cur) = decode_type_873(cur, child)?;
    let (f67, cur) = decode_type_874(cur, child)?;
    let (f68, cur) = decode_type_876(cur, child)?;
    let (f69, cur) = decode_type_876(cur, child)?;
    let (f70, cur) = decode_type_877(cur, child)?;
    let (f71, cur) = decode_type_878(cur, child)?;
    let (f72, cur) = decode_type_872(cur, child)?;
    let (f73, cur) = decode_type_879(cur, child)?;
    let (f74, cur) = decode_type_874(cur, child)?;
    let (f75, cur) = decode_type_874(cur, child)?;
    let (f76, cur) = decode_type_874(cur, child)?;
    Ok((
        crate::types::SelectiveMetagraph {
            netuid: f0,
            name: f1,
            symbol: f2,
            identity: f3,
            network_registered_at: f4,
            owner_hotkey: f5,
            owner_coldkey: f6,
            block: f7,
            tempo: f8,
            last_step: f9,
            blocks_since_last_step: f10,
            subnet_emission: f11,
            alpha_in: f12,
            alpha_out: f13,
            tao_in: f14,
            alpha_out_emission: f15,
            alpha_in_emission: f16,
            tao_in_emission: f17,
            pending_alpha_emission: f18,
            pending_root_emission: f19,
            subnet_volume: f20,
            moving_price: f21,
            rho: f22,
            kappa: f23,
            min_allowed_weights: f24,
            max_weights_limit: f25,
            weights_version: f26,
            weights_rate_limit: f27,
            activity_cutoff: f28,
            max_validators: f29,
            num_uids: f30,
            max_uids: f31,
            burn: f32,
            difficulty: f33,
            registration_allowed: f34,
            pow_registration_allowed: f35,
            immunity_period: f36,
            min_difficulty: f37,
            max_difficulty: f38,
            min_burn: f39,
            max_burn: f40,
            adjustment_alpha: f41,
            adjustment_interval: f42,
            target_regs_per_interval: f43,
            max_regs_per_block: f44,
            serving_rate_limit: f45,
            commit_reveal_weights_enabled: f46,
            commit_reveal_period: f47,
            liquid_alpha_enabled: f48,
            alpha_high: f49,
            alpha_low: f50,
            bonds_moving_avg: f51,
            hotkeys: f52,
            coldkeys: f53,
            identities: f54,
            axons: f55,
            active: f56,
            validator_permit: f57,
            pruning_score: f58,
            last_update: f59,
            emission: f60,
            dividends: f61,
            incentives: f62,
            consensus: f63,
            trust: f64,
            rank: f65,
            block_at_registration: f66,
            alpha_stake: f67,
            tao_stake: f68,
            total_stake: f69,
            tao_dividends_per_hotkey: f70,
            alpha_dividends_per_hotkey: f71,
            validators: f72,
            commitments: f73,
            collateral_locked: f74,
            collateral_min: f75,
            collateral_earned: f76,
        },
        cur,
    ))
}

pub(crate) fn decode_type_860<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, u8>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_840(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_861<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<Option<crate::types::SubnetIdentityV3<'a>>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_70(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_862<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u64>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_13(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_863<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u16>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_190(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_864<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::AlphaBalance>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_815(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_865<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<u128>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_842(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_866<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::FixedI128>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_355(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_867<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<bool>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_10(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_868<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::AccountId32>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_183(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_869<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Option<crate::cursor::Cursor<'a, Option<crate::types::ChainIdentityV2<'a>>>>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_846(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_870<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::AxonInfo>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_848(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_871<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, bool>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_536(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_872<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, u16>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_849(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_873<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, u64>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_191(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_874<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::AlphaBalance>>, &'a [u8]), DecodeError>
{
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_850(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_875<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::PerU16>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_851(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_876<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::cursor::Cursor<'a, crate::types::TaoBalance>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_852(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_877<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        Option<crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::TaoBalance)>>,
        &'a [u8],
    ),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_853(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_878<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        Option<crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::AlphaBalance)>>,
        &'a [u8],
    ),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_818(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_879<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        Option<
            crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::cursor::Cursor<'a, u8>)>,
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_880(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_880<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::cursor::Cursor<'a, u8>)>,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_881), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_881(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_881), tail))
}

pub(crate) fn decode_type_881<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, crate::cursor::Cursor<'a, u8>), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_840(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_882<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Option<crate::cursor::Cursor<'a, crate::types::HyperparamEntry<'a>>>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_883(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_883<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::HyperparamEntry<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_884), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_884(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_884), tail))
}

pub(crate) fn decode_type_884<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::HyperparamEntry<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    let (f1, cur) = decode_type_885(cur, child)?;
    Ok((crate::types::HyperparamEntry { name: f0, value: f1 }, cur))
}

pub(crate) fn decode_type_885<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::HyperparamValue, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_10(cur, child)?;
            Ok((crate::types::HyperparamValue::Bool(f0), cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_190(cur, child)?;
            Ok((crate::types::HyperparamValue::U16(f0), cur))
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_143(cur, child)?;
            Ok((crate::types::HyperparamValue::U32(f0), cur))
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_13(cur, child)?;
            Ok((crate::types::HyperparamValue::U64(f0), cur))
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_842(cur, child)?;
            Ok((crate::types::HyperparamValue::U128(f0), cur))
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_182(cur, child)?;
            Ok((crate::types::HyperparamValue::TaoBalance(f0), cur))
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_836(cur, child)?;
            Ok((crate::types::HyperparamValue::I32F32(f0), cur))
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_59(cur, child)?;
            Ok((crate::types::HyperparamValue::U64F64(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_886<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetEmissionWeightsInfo<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_887(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_887<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetEmissionWeightsInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_191(cur, child)?;
    let (f2, cur) = decode_type_13(cur, child)?;
    let (f3, cur) = decode_type_13(cur, child)?;
    let (f4, cur) = decode_type_13(cur, child)?;
    let (f5, cur) = decode_type_13(cur, child)?;
    let (f6, cur) = decode_type_13(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_13(cur, child)?;
    let (f9, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::SubnetEmissionWeightsInfo {
            netuid: f0,
            weights: f1,
            burn: f2,
            recycle: f3,
            owner: f4,
            validator: f5,
            miner: f6,
            root_baseline_share: f7,
            root_share: f8,
            created_via_lease: f9,
        },
        cur,
    ))
}

pub(crate) fn decode_type_888<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::SubnetEmissionWeightsInfoV2<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_889(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_889<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetEmissionWeightsInfoV2<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_54(cur, child)?;
    let (f1, cur) = decode_type_191(cur, child)?;
    let (f2, cur) = decode_type_13(cur, child)?;
    let (f3, cur) = decode_type_13(cur, child)?;
    let (f4, cur) = decode_type_13(cur, child)?;
    let (f5, cur) = decode_type_13(cur, child)?;
    let (f6, cur) = decode_type_13(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_13(cur, child)?;
    let (f9, cur) = decode_type_10(cur, child)?;
    let (f10, cur) = decode_type_809(cur, child)?;
    Ok((
        crate::types::SubnetEmissionWeightsInfoV2 {
            netuid: f0,
            weights: f1,
            burn: f2,
            recycle: f3,
            owner: f4,
            validator: f5,
            miner: f6,
            root_baseline_share: f7,
            root_share: f8,
            created_via_lease: f9,
            gamma_shares: f10,
        },
        cur,
    ))
}

pub(crate) fn decode_type_890<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((Option<u64>, bool, i128, u128, i128), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_202(cur, child)?;
    let (e1, cur) = decode_type_10(cur, child)?;
    let (e2, cur) = decode_type_356(cur, child)?;
    let (e3, cur) = decode_type_9(cur, child)?;
    let (e4, cur) = decode_type_356(cur, child)?;
    Ok(((e0, e1, e2, e3, e4), cur))
}

pub(crate) fn decode_type_891<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, i128, u128, i128, u16)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_892), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_892(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_892), tail))
}

pub(crate) fn decode_type_892<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, i128, u128, i128, u16), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_356(cur, child)?;
    let (e2, cur) = decode_type_9(cur, child)?;
    let (e3, cur) = decode_type_356(cur, child)?;
    let (e4, cur) = decode_type_43(cur, child)?;
    Ok(((e0, e1, e2, e3, e4), cur))
}

pub(crate) fn decode_type_893<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::EmissionGateInfo>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_894(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_894<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::EmissionGateInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_9(cur, child)?;
    let (f2, cur) = decode_type_9(cur, child)?;
    let (f3, cur) = decode_type_9(cur, child)?;
    let (f4, cur) = decode_type_9(cur, child)?;
    let (f5, cur) = decode_type_9(cur, child)?;
    let (f6, cur) = decode_type_43(cur, child)?;
    let (f7, cur) = decode_type_9(cur, child)?;
    let (f8, cur) = decode_type_9(cur, child)?;
    Ok((
        crate::types::EmissionGateInfo {
            netuid: f0,
            raw_price: f1,
            unmatured_u: f2,
            initial_funding_u: f3,
            effective_price: f4,
            price_gate_mult: f5,
            flow_rank: f6,
            flow_gate_mult: f7,
            final_weight: f8,
        },
        cur,
    ))
}

pub(crate) fn decode_type_895<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::EmissionGateInfo>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_894), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_894(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_894), tail))
}

pub(crate) fn decode_type_896<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FlowParams, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_202(cur, child)?;
    let (f1, cur) = decode_type_10(cur, child)?;
    let (f2, cur) = decode_type_10(cur, child)?;
    let (f3, cur) = decode_type_9(cur, child)?;
    let (f4, cur) = decode_type_7(cur, child)?;
    let (f5, cur) = decode_type_7(cur, child)?;
    let (f6, cur) = decode_type_43(cur, child)?;
    let (f7, cur) = decode_type_9(cur, child)?;
    let (f8, cur) = decode_type_9(cur, child)?;
    let (f9, cur) = decode_type_9(cur, child)?;
    let (f10, cur) = decode_type_7(cur, child)?;
    let (f11, cur) = decode_type_7(cur, child)?;
    let (f12, cur) = decode_type_7(cur, child)?;
    let (f13, cur) = decode_type_7(cur, child)?;
    let (f14, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::FlowParams {
            start_block: f0,
            price_gate_enabled: f1,
            flow_gate_enabled: f2,
            price_maturity_lambda: f3,
            decay_rate: f4,
            maturity_rate: f5,
            bar_rank: f6,
            bar_quantile: f7,
            gate_exponent: f8,
            temperature: f9,
            burn_bonus_bps: f10,
            flow_lock_bonus_bps: f11,
            short_min_hold: f12,
            cover_cap_bps: f13,
            pending_cover_bps: f14,
        },
        cur,
    ))
}

pub(crate) fn decode_type_897<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::StakeInfo>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_898), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_898(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_898), tail))
}

pub(crate) fn decode_type_898<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::StakeInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_54(cur, child)?;
    let (f3, cur) = decode_type_815(cur, child)?;
    let (f4, cur) = decode_type_13(cur, child)?;
    let (f5, cur) = decode_type_815(cur, child)?;
    let (f6, cur) = decode_type_182(cur, child)?;
    let (f7, cur) = decode_type_13(cur, child)?;
    let (f8, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::StakeInfo {
            hotkey: f0,
            coldkey: f1,
            netuid: f2,
            stake: f3,
            locked: f4,
            emission: f5,
            tao_emission: f6,
            drain: f7,
            is_registered: f8,
        },
        cur,
    ))
}

pub(crate) fn decode_type_899<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<
            'a,
            (crate::types::AccountId32, crate::cursor::Cursor<'a, crate::types::StakeInfo>),
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_900), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_900(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_900), tail))
}

pub(crate) fn decode_type_900<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::types::AccountId32, crate::cursor::Cursor<'a, crate::types::StakeInfo>), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_897(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_901<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::StakeInfo>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_898(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_903<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<
            'a,
            (
                crate::types::AccountId32,
                crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::StakeAvailability)>,
            ),
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_908(input, child)
}

pub(crate) fn decode_type_904<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::StakeAvailability)>, &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    decode_type_906(input, child)
}

pub(crate) fn decode_type_905<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::StakeAvailability, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_815(cur, child)?;
    let (f1, cur) = decode_type_815(cur, child)?;
    let (f2, cur) = decode_type_815(cur, child)?;
    Ok((crate::types::StakeAvailability { total: f0, locked: f1, available: f2 }, cur))
}

pub(crate) fn decode_type_906<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::StakeAvailability)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_907), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_907(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_907), tail))
}

pub(crate) fn decode_type_907<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, crate::types::StakeAvailability), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_905(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_908<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<
            'a,
            (
                crate::types::AccountId32,
                crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::StakeAvailability)>,
            ),
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_909), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_909(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_909), tail))
}

pub(crate) fn decode_type_909<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        (
            crate::types::AccountId32,
            crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::StakeAvailability)>,
        ),
        &'a [u8],
    ),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_904(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_911<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::LockState>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_514(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_912<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::CommitBurnParameters>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_636(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_913<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<
            'a,
            (crate::types::NetUid, crate::types::AlphaBalance, crate::types::TaoBalance),
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_914), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_914(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_914), tail))
}

pub(crate) fn decode_type_914<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::types::NetUid, crate::types::AlphaBalance, crate::types::TaoBalance), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_44(cur, child)?;
    let (e2, cur) = decode_type_6(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_915<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketSummary<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_6(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_6(cur, child)?;
    let (f6, cur) = decode_type_916(cur, child)?;
    Ok((
        crate::types::BasketSummary {
            hotkey: f0,
            nav_tao: f1,
            spot_nav_tao: f2,
            shares: f3,
            deposited_tao: f4,
            redeemed_tao: f5,
            holdings: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_916<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BasketHolding>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_917), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_917(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_917), tail))
}

pub(crate) fn decode_type_917<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketHolding, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_44(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_6(cur, child)?;
    Ok((
        crate::types::BasketHolding { netuid: f0, alpha: f1, spot_tao: f2, realizable_tao: f3 },
        cur,
    ))
}

pub(crate) fn decode_type_918<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BasketSummary<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_915), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_915(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_915), tail))
}

pub(crate) fn decode_type_919<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        crate::cursor::Cursor<'a, (crate::types::AccountId32, u64, crate::types::TaoBalance)>,
        &'a [u8],
    ),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_920), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_920(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_920), tail))
}

pub(crate) fn decode_type_920<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::AccountId32, u64, crate::types::TaoBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_0(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    let (e2, cur) = decode_type_6(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_921<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::BasketPosition>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_922(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_922<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketPosition, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_6(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_6(cur, child)?;
    Ok((
        crate::types::BasketPosition {
            hotkey: f0,
            beta: f1,
            beta_total: f2,
            nav_tao: f3,
            value_tao: f4,
            spot_value_tao: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_923<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BasketPosition>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_922), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_922(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_922), tail))
}

pub(crate) fn decode_type_924<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::BetaPricing>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_925(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_925<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaPricing, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_59(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_59(cur, child)?;
    let (f4, cur) = decode_type_59(cur, child)?;
    let (f5, cur) = decode_type_59(cur, child)?;
    let (f6, cur) = decode_type_59(cur, child)?;
    let (f7, cur) = decode_type_59(cur, child)?;
    let (f8, cur) = decode_type_7(cur, child)?;
    let (f9, cur) = decode_type_10(cur, child)?;
    let (f10, cur) = decode_type_6(cur, child)?;
    let (f11, cur) = decode_type_7(cur, child)?;
    let (f12, cur) = decode_type_59(cur, child)?;
    Ok((
        crate::types::BetaPricing {
            hotkey: f0,
            spot_price: f1,
            display_price: f2,
            stake_price: f3,
            staker_yield: f4,
            staker_twr: f5,
            bag_index: f6,
            stake_index: f7,
            first_block: f8,
            provisional: f9,
            spot_nav_tao: f10,
            shares: f11,
            display_shares: f12,
        },
        cur,
    ))
}

pub(crate) fn decode_type_926<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaPricingPage<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_927(cur, child)?;
    let (f1, cur) = decode_type_81(cur, child)?;
    Ok((crate::types::BetaPricingPage { pricing: f0, next: f1 }, cur))
}

pub(crate) fn decode_type_927<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BetaPricing>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_925), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_925(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_925), tail))
}

pub(crate) fn decode_type_928<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::BetaPosition>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_929(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_929<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BetaPosition, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_59(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_6(cur, child)?;
    let (f6, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::BetaPosition {
            hotkey: f0,
            beta: f1,
            display_beta: f2,
            display_price: f3,
            value_tao: f4,
            spot_value_tao: f5,
            provisional: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_930<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BetaPosition>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_929), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_929(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_929), tail))
}

pub(crate) fn decode_type_931<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketTradingStatus, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_10(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_6(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    Ok((
        crate::types::BasketTradingStatus {
            enabled: f0,
            frozen: f1,
            refill_blocks: f2,
            tao_available: f3,
            budget_tao: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_932<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::BasketClaimPreview>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_933(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_933<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketClaimPreview, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_6(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_4(cur, child)?;
    let (f6, cur) = decode_type_4(cur, child)?;
    let (f7, cur) = decode_type_4(cur, child)?;
    let (f8, cur) = decode_type_4(cur, child)?;
    let (f9, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::BasketClaimPreview {
            hotkey: f0,
            owed_shares: f1,
            accrued_tao: f2,
            redeemable_tao: f3,
            forfeited_tao_est: f4,
            rows: f5,
            rows_to_sell: f6,
            dust_rows: f7,
            swept: f8,
            flushed_credits: f9,
        },
        cur,
    ))
}

pub(crate) fn decode_type_934<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::BasketClaimPreview>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_933), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_933(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_933), tail))
}

pub(crate) fn decode_type_935<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::BasketRedeemPreview>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_936(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_936<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BasketRedeemPreview, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_0(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_6(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_6(cur, child)?;
    let (f6, cur) = decode_type_4(cur, child)?;
    let (f7, cur) = decode_type_4(cur, child)?;
    let (f8, cur) = decode_type_4(cur, child)?;
    let (f9, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::BasketRedeemPreview {
            hotkey: f0,
            owed_shares: f1,
            shares: f2,
            gross_tao: f3,
            redeemable_tao: f4,
            forfeited_tao_est: f5,
            rows: f6,
            rows_to_sell: f7,
            dust_rows: f8,
            swept: f9,
        },
        cur,
    ))
}

pub(crate) fn decode_type_937<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::GammaDepositInfo>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_938(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_938<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::GammaDepositInfo, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_0(cur, child)?;
    let (f2, cur) = decode_type_583(cur, child)?;
    let (f3, cur) = decode_type_76(cur, child)?;
    Ok((crate::types::GammaDepositInfo { netuid: f0, hotkey: f1, deposit: f2, spendable: f3 }, cur))
}

pub(crate) fn decode_type_939<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::GammaDepositInfo>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_938), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_938(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_938), tail))
}

pub(crate) fn decode_type_940<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (
        Result<
            (crate::types::AlphaBalance, crate::types::TaoBalance, crate::types::GammaBalance),
            crate::types::DispatchError,
        >,
        &'a [u8],
    ),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_941(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_941<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    ((crate::types::AlphaBalance, crate::types::TaoBalance, crate::types::GammaBalance), &'a [u8]),
    DecodeError,
> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_44(cur, child)?;
    let (e1, cur) = decode_type_6(cur, child)?;
    let (e2, cur) = decode_type_76(cur, child)?;
    Ok(((e0, e1, e2), cur))
}

pub(crate) fn decode_type_942<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::GammaBalance)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_943), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_943(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_943), tail))
}

pub(crate) fn decode_type_943<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::NetUid, crate::types::GammaBalance), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_42(cur, child)?;
    let (e1, cur) = decode_type_76(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_944<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ProxyTypeInfo<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_945), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_945(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_945), tail))
}

pub(crate) fn decode_type_945<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ProxyTypeInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    let (f1, cur) = decode_type_2(cur, child)?;
    let (f2, cur) = decode_type_10(cur, child)?;
    Ok((crate::types::ProxyTypeInfo { name: f0, index: f1, deprecated: f2 }, cur))
}

pub(crate) fn decode_type_946<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::ProxyFilterInfo<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_947), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_947(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_947), tail))
}

pub(crate) fn decode_type_947<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ProxyFilterInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_2(cur, child)?;
    let (f1, cur) = decode_type_15(cur, child)?;
    let (f2, cur) = decode_type_10(cur, child)?;
    let (f3, cur) = decode_type_948(cur, child)?;
    Ok((
        crate::types::ProxyFilterInfo { proxy_type: f0, name: f1, deprecated: f2, filter_mode: f3 },
        cur,
    ))
}

pub(crate) fn decode_type_948<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::FilterMode<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((crate::types::FilterMode::AllowAll, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_949(cur, child)?;
            Ok((crate::types::FilterMode::Allow(f0), cur))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_949<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::CallInfo<'a>>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_950), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_950(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_950), tail))
}

pub(crate) fn decode_type_950<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CallInfo<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    let (f1, cur) = decode_type_2(cur, child)?;
    let (f2, cur) = decode_type_15(cur, child)?;
    let (f3, cur) = decode_type_2(cur, child)?;
    let (f4, cur) = decode_type_951(cur, child)?;
    Ok((
        crate::types::CallInfo {
            pallet_name: f0,
            pallet_index: f1,
            call_name: f2,
            call_index: f3,
            constraint: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_951<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::CallConstraint<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_952(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_952<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CallConstraint<'a>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_15(cur, child)?;
            let (f1, cur) = decode_type_9(cur, child)?;
            Ok((crate::types::CallConstraint::ParamLessThan { param_name: f0, limit: f1 }, cur))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let cur = rest;
            let (f0, cur) = decode_type_15(cur, child)?;
            let (f1, cur) = decode_type_15(cur, child)?;
            let (f2, cur) = decode_type_15(cur, child)?;
            Ok((
                crate::types::CallConstraint::NestedCallMustBe {
                    param_name: f0,
                    pallet_name: f1,
                    call_name: f2,
                },
                cur,
            ))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_953<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BabeConfiguration<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_556(cur, child)?;
    let (f3, cur) = decode_type_954(cur, child)?;
    let (f4, cur) = decode_type_1(cur, child)?;
    let (f5, cur) = decode_type_957(cur, child)?;
    Ok((
        crate::types::BabeConfiguration {
            slot_duration: f0,
            epoch_length: f1,
            c: f2,
            authorities: f3,
            randomness: f4,
            allowed_slots: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_954<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (crate::cursor::Cursor<'a, (crate::types::SpConsensusBabePublic, u64)>, &'a [u8]),
    DecodeError,
> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_955), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_955(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_955), tail))
}

pub(crate) fn decode_type_955<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<((crate::types::SpConsensusBabePublic, u64), &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (e0, cur) = decode_type_956(cur, child)?;
    let (e1, cur) = decode_type_7(cur, child)?;
    Ok(((e0, e1), cur))
}

pub(crate) fn decode_type_956<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SpConsensusBabePublic, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_1(cur, child)?;
    Ok((crate::types::SpConsensusBabePublic(f0), cur))
}

pub(crate) fn decode_type_957<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::AllowedSlots, &'a [u8]), DecodeError> {
    let _ = depth;
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => Ok((crate::types::AllowedSlots::PrimarySlots, rest)),
        1 => Ok((crate::types::AllowedSlots::PrimaryAndSecondaryPlainSlots, rest)),
        2 => Ok((crate::types::AllowedSlots::PrimaryAndSecondaryVrfSlots, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_958<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::Epoch<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_99(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_954(cur, child)?;
    let (f4, cur) = decode_type_1(cur, child)?;
    let (f5, cur) = decode_type_959(cur, child)?;
    Ok((
        crate::types::Epoch {
            epoch_index: f0,
            start_slot: f1,
            duration: f2,
            authorities: f3,
            randomness: f4,
            config: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_959<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BabeEpochConfiguration, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_556(cur, child)?;
    let (f1, cur) = decode_type_957(cur, child)?;
    Ok((crate::types::BabeEpochConfiguration { c: f0, allowed_slots: f1 }, cur))
}

pub(crate) fn decode_type_960<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::OpaqueKeyOwnershipProof<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_961(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_961<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OpaqueKeyOwnershipProof<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_15(cur, child)?;
    Ok((crate::types::OpaqueKeyOwnershipProof(f0), cur))
}

pub(crate) fn decode_type_963<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ParamsView, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_136(cur, child)?;
    let (f2, cur) = decode_type_137(cur, child)?;
    Ok((crate::types::ParamsView { is_shorting_enabled: f0, short: f1, lending: f2 }, cur))
}

pub(crate) fn decode_type_964<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::MarketViewV1>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_965(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_965<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MarketViewV1, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_7(cur, child)?;
    let (f5, cur) = decode_type_7(cur, child)?;
    let (f6, cur) = decode_type_7(cur, child)?;
    let (f7, cur) = decode_type_4(cur, child)?;
    let (f8, cur) = decode_type_4(cur, child)?;
    let (f9, cur) = decode_type_7(cur, child)?;
    let (f10, cur) = decode_type_7(cur, child)?;
    let (f11, cur) = decode_type_4(cur, child)?;
    let (f12, cur) = decode_type_10(cur, child)?;
    let (f13, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::MarketViewV1 {
            pool_tao: f0,
            pool_alpha: f1,
            spot_price: f2,
            synthetic_outstanding: f3,
            residual_alpha: f4,
            short_proceeds_total: f5,
            cap_room: f6,
            staker_yield_bps: f7,
            base_rate_bps: f8,
            long_lift_total: f9,
            long_cap_room: f10,
            long_base_rate_bps: f11,
            in_emission_set: f12,
            is_dissolving: f13,
        },
        cur,
    ))
}

pub(crate) fn decode_type_966<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::MarketView>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_967(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_967<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::MarketView, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_59(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_7(cur, child)?;
    let (f5, cur) = decode_type_7(cur, child)?;
    let (f6, cur) = decode_type_7(cur, child)?;
    let (f7, cur) = decode_type_4(cur, child)?;
    let (f8, cur) = decode_type_4(cur, child)?;
    let (f9, cur) = decode_type_7(cur, child)?;
    let (f10, cur) = decode_type_7(cur, child)?;
    let (f11, cur) = decode_type_4(cur, child)?;
    let (f12, cur) = decode_type_4(cur, child)?;
    let (f13, cur) = decode_type_10(cur, child)?;
    let (f14, cur) = decode_type_10(cur, child)?;
    Ok((
        crate::types::MarketView {
            pool_tao: f0,
            pool_alpha: f1,
            spot_price: f2,
            synthetic_outstanding: f3,
            residual_alpha: f4,
            short_proceeds_total: f5,
            cap_room: f6,
            staker_yield_bps: f7,
            base_rate_bps: f8,
            long_lift_total: f9,
            long_cap_room: f10,
            long_staker_yield_bps: f11,
            long_base_rate_bps: f12,
            in_emission_set: f13,
            is_dissolving: f14,
        },
        cur,
    ))
}

pub(crate) fn decode_type_968<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::PositionView>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_969(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_969<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::PositionView, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_718(cur, child)?;
    let (f2, cur) = decode_type_0(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    let (f5, cur) = decode_type_4(cur, child)?;
    let (f6, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::PositionView {
            netuid: f0,
            position: f1,
            custody: f2,
            notional: f3,
            rate_bps: f4,
            ends_from: f5,
            ends_by: f6,
        },
        cur,
    ))
}

pub(crate) fn decode_type_970<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::PositionView>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_969), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_969(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_969), tail))
}

pub(crate) fn decode_type_971<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Result<crate::types::OpenQuote, crate::types::DispatchError>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_972(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_972<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::OpenQuote, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::OpenQuote { proceeds: f0, notional: f1, cover: f2, min_collateral: f3 }, cur))
}

pub(crate) fn decode_type_973<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Result<crate::types::CloseQuote, crate::types::DispatchError>, &'a [u8]), DecodeError>
{
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_974(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_974<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::CloseQuote, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::CloseQuote { interest: f0, cost: f1, refund: f2 }, cur))
}

pub(crate) fn decode_type_975<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongParamsView, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_10(cur, child)?;
    let (f1, cur) = decode_type_10(cur, child)?;
    let (f2, cur) = decode_type_138(cur, child)?;
    Ok((
        crate::types::LongParamsView {
            is_longing_enabled: f0,
            is_buy_longing_enabled: f1,
            long: f2,
        },
        cur,
    ))
}

pub(crate) fn decode_type_976<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::LongPositionView>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_977(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_977<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongPositionView, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_722(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_4(cur, child)?;
    let (f4, cur) = decode_type_4(cur, child)?;
    let (f5, cur) = decode_type_4(cur, child)?;
    Ok((
        crate::types::LongPositionView {
            netuid: f0,
            position: f1,
            sale_value: f2,
            rate_bps: f3,
            ends_from: f4,
            ends_by: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_978<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::LongPositionView>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_977), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_977(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_977), tail))
}

pub(crate) fn decode_type_979<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Result<crate::types::LongOpenQuote, crate::types::DispatchError>, &'a [u8]), DecodeError>
{
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_980(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_980<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongOpenQuote, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::LongOpenQuote { lifted_alpha: f0, required_alpha: f1 }, cur))
}

pub(crate) fn decode_type_981<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::LongCloseQuote, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_982(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_982<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::LongCloseQuote, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::LongCloseQuote {
            interest_burned: f0,
            alpha_sold: f1,
            lifted_tao: f2,
            lifted_alpha: f3,
            collateral_returned: f4,
        },
        cur,
    ))
}

pub(crate) fn decode_type_983<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::BuyLongOpenQuote, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_984(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_984<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BuyLongOpenQuote, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::BuyLongOpenQuote { lifted_alpha: f0, required_alpha: f1, alpha_bought: f2 },
        cur,
    ))
}

pub(crate) fn decode_type_985<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<
    (Result<crate::types::BuyLongCloseQuote, crate::types::DispatchError>, &'a [u8]),
    DecodeError,
> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_986(rest, child)?;
            Ok((Ok(inner), tail))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_27(rest, child)?;
            Ok((Err(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_986<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::BuyLongCloseQuote, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_7(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    let (f2, cur) = decode_type_7(cur, child)?;
    let (f3, cur) = decode_type_7(cur, child)?;
    let (f4, cur) = decode_type_7(cur, child)?;
    let (f5, cur) = decode_type_7(cur, child)?;
    Ok((
        crate::types::BuyLongCloseQuote {
            interest_burned: f0,
            interest_alpha_sold: f1,
            lifted_tao: f2,
            alpha_sold: f3,
            lifted_alpha: f4,
            collateral_returned: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_987<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::cursor::Cursor<'a, crate::types::SubnetPrice>, &'a [u8]), DecodeError> {
    let (count, rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if count == 0 {
        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_988), rest));
    }
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut tail = rest;
    for _ in 0..count {
        tail = crate::codec::skip::skip_type_988(tail, child)?;
    }
    let span = rest.len().saturating_sub(tail.len());
    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;
    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_988), tail))
}

pub(crate) fn decode_type_988<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SubnetPrice, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_42(cur, child)?;
    let (f1, cur) = decode_type_7(cur, child)?;
    Ok((crate::types::SubnetPrice { netuid: f0, price: f1 }, cur))
}

pub(crate) fn decode_type_989<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::SimSwapResult, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_6(cur, child)?;
    let (f1, cur) = decode_type_44(cur, child)?;
    let (f2, cur) = decode_type_6(cur, child)?;
    let (f3, cur) = decode_type_44(cur, child)?;
    let (f4, cur) = decode_type_6(cur, child)?;
    let (f5, cur) = decode_type_44(cur, child)?;
    Ok((
        crate::types::SimSwapResult {
            tao_amount: f0,
            alpha_amount: f1,
            tao_fee: f2,
            alpha_fee: f3,
            tao_slippage: f4,
            alpha_slippage: f5,
        },
        cur,
    ))
}

pub(crate) fn decode_type_990<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::ShieldedTransaction<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_991(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn decode_type_991<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(crate::types::ShieldedTransaction<'a>, &'a [u8]), DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let cur = input;
    let (f0, cur) = decode_type_234(cur, child)?;
    let (f1, cur) = decode_type_15(cur, child)?;
    let (f2, cur) = decode_type_15(cur, child)?;
    let (f3, cur) = decode_type_241(cur, child)?;
    Ok((
        crate::types::ShieldedTransaction { key_hash: f0, kem_ct: f1, aead_ct: f2, nonce: f3 },
        cur,
    ))
}

pub(crate) fn decode_type_992<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(Option<crate::types::FpSelfContainedUncheckedExtrinsic<'a>>, &'a [u8]), DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok((None, rest))
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let (inner, tail) = decode_type_448(rest, child)?;
            Ok((Some(inner), tail))
        }
        _ => Err(DecodeError::Malformed),
    }
}
