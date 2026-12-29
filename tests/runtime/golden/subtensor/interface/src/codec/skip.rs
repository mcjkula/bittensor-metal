//! Static-dispatch SCALE wire validators and skippers.

use crate::error::DecodeError;
use bittensor_metadata::depth::Depth;

pub(crate) fn skip_type_0(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(crate::codec::take_chunk::<32>(input)?.1)
}

pub(crate) fn skip_type_1(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<32>(input)?.1)
}

pub(crate) fn skip_type_2(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<1>(input)?.1)
}

pub(crate) fn skip_type_4(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<4>(input)?.1)
}

pub(crate) fn skip_type_6(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_7(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<8>(input)?.1)
}

pub(crate) fn skip_type_9(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<16>(input)?.1)
}

pub(crate) fn skip_type_10(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::decode_bool(input)?.1)
}

pub(crate) fn skip_type_12(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_13(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u64, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_14(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(crate::codec::take_chunk::<32>(input)?.1)
}

pub(crate) fn skip_type_15(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    Ok(crate::codec::decode_bytes(input, depth)?.1)
}

pub(crate) fn skip_type_18(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_19(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_19(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_19(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        8 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_19(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<4>(input)?.1)
}

pub(crate) fn skip_type_21(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_127(rest, child)?;
    rest = skip_type_22(rest, child)?;
    rest = skip_type_51(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_22(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_23(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_33(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_37(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_39(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_40(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_82(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_83(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_85(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_86(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_92(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_94(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_97(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_99(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_108(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_110(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_114(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_115(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_117(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_118(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_121(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_122(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_126(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_23(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_24(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_27(cur, child)?;
            cur = skip_type_24(cur, child)?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_24(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_25(rest, child)?;
    rest = skip_type_26(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_25(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_26(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_27(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let mut cur = rest;
            cur = skip_type_28(cur, child)?;
            Ok(cur)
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
            let mut cur = rest;
            cur = skip_type_29(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_30(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_31(cur, child)?;
            Ok(cur)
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
            let mut cur = rest;
            cur = skip_type_32(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_28(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_19(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_29(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        8 => {
            let _ = depth;
            Ok(rest)
        }
        9 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_30(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_31(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_32(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_33(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_34(cur, child)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_34(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_35(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_35(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_36(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_37(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_38(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_38(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_39(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_40(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_45(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_49(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_49(cur, child)?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_51(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_52(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        90 => {
            let _ = depth;
            Ok(rest)
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_56(cur, child)?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_57(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        135 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_69(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_58(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        142 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        143 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        146 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_71(cur, child)?;
            Ok(cur)
        }
        147 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        148 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        150 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        152 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        153 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        154 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_72(cur, child)?;
            Ok(cur)
        }
        155 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        156 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        157 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        158 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_73(cur, child)?;
            Ok(cur)
        }
        159 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        160 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_74(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        162 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        164 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        165 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        166 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        167 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        168 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        169 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_77(cur, child)?;
            Ok(cur)
        }
        170 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        171 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        172 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        173 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_74(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        174 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        175 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        176 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_41(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(crate::codec::take_chunk::<2>(input)?.1)
}

pub(crate) fn skip_type_42(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<2>(input)?.1)
}

pub(crate) fn skip_type_43(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_44(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(crate::codec::take_chunk::<2>(input)?.1)
}

pub(crate) fn skip_type_45(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<2>(input)?.1)
}

pub(crate) fn skip_type_46(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_47(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_48(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_48(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_49(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_50(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_50(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_51(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_14(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_52(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_53(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_53(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u16, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_54(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(crate::codec::take_chunk::<20>(input)?.1)
}

pub(crate) fn skip_type_55(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<20>(input)?.1)
}

pub(crate) fn skip_type_56(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_57(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_43(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_58(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_69(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_70(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_70(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_71(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_72(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_73(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_7(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_74(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_75(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_76(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_77(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_78(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_78(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_79(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_80(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_81(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_27(cur, child)?;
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
            let mut cur = rest;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        6 => {
            let _ = depth;
            Ok(rest)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_82(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_83(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_84(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_84(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_84(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_84(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_85(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_86(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_88(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_87(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_88(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_89(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_91(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_90(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let _ = depth;
            Ok(rest)
        }
        14 => {
            let _ = depth;
            Ok(rest)
        }
        15 => {
            let _ = depth;
            Ok(rest)
        }
        16 => {
            let _ = depth;
            Ok(rest)
        }
        17 => {
            let _ = depth;
            Ok(rest)
        }
        18 => {
            let _ = depth;
            Ok(rest)
        }
        19 => {
            let _ = depth;
            Ok(rest)
        }
        20 => {
            let _ = depth;
            Ok(rest)
        }
        21 => {
            let _ = depth;
            Ok(rest)
        }
        22 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_91(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_92(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_93(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_93(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_94(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_95(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_96(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_95(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let _ = depth;
            Ok(rest)
        }
        14 => {
            let _ = depth;
            Ok(rest)
        }
        15 => {
            let _ = depth;
            Ok(rest)
        }
        16 => {
            let _ = depth;
            Ok(rest)
        }
        17 => {
            let _ = depth;
            Ok(rest)
        }
        18 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_96(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_97(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_98(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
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

pub(crate) fn skip_type_98(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_99(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_100(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_100(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_101(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_102(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_106(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_107(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_101(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_102(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let mut cur = rest;
            cur = skip_type_103(cur, child)?;
            Ok(cur)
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
            let mut cur = rest;
            cur = skip_type_104(cur, child)?;
            Ok(cur)
        }
        14 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_103(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_104(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_105(input, child)
}

pub(crate) fn skip_type_105(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::decode_str(input)?.1)
}

pub(crate) fn skip_type_106(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_107(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let mut cur = rest;
            cur = skip_type_102(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_104(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_108(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_109(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_109(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_51(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_110(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_111(cur, child)?;
            Ok(cur)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_113(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_111(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(crate::codec::take_chunk::<32>(input)?.1)
}

pub(crate) fn skip_type_113(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_114(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_73(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_115(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_116(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_117(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_118(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_119(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_119(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_121(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_122(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_123(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_124(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_125(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_123(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_124(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_125(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_126(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_127(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_130(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u32, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_132(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_133(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_135(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_133(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_134(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_134(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_135(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_15(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_146(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_147(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_147(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<8>(input)?.1)
}

pub(crate) fn skip_type_149(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_132(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_150(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_151(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_163(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_169(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_186(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_191(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_192(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_194(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_195(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_197(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_199(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_329(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_342(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_343(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_358(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_363(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_364(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_377(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_379(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_384(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_387(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_391(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_406(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_150(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_13(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_151(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_152(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_152(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_152(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_153(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_153(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_154(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_159(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_154(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_158(rest, child)?;
    rest = skip_type_158(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_155(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_156(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_157(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_157(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<64>(input)?.1)
}

pub(crate) fn skip_type_158(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_155(rest, child)?;
    rest = skip_type_156(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_159(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    skip_type_154(input, depth)
}

pub(crate) fn skip_type_162(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = (input, depth);
    Err(DecodeError::Malformed)
}

pub(crate) fn skip_type_163(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_167(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_168(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_164(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_165(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_165(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(input)
}

pub(crate) fn skip_type_166(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u64, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_167(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_0(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_168(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_169(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_52(cur, child)?;
            cur = skip_type_171(cur, child)?;
            cur = skip_type_175(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_52(cur, child)?;
            cur = skip_type_51(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_176(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_177(cur, child)?;
            cur = skip_type_177(cur, child)?;
            cur = skip_type_177(cur, child)?;
            cur = skip_type_73(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_9(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_9(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_9(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        152 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_178(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_178(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_49(cur, child)?;
            Ok(cur)
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_69(cur, child)?;
            Ok(cur)
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_179(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_56(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_176(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_176(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_181(cur, child)?;
            Ok(cur)
        }
        148 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        147 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        150 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_183(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        155 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        127 => {
            let _ = depth;
            Ok(rest)
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        156 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        133 => {
            let _ = depth;
            Ok(rest)
        }
        154 => {
            let _ = depth;
            Ok(rest)
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        135 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        142 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        153 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        143 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        157 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        166 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_75(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        167 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_75(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        160 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        168 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        175 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_75(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        176 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        177 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        169 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        170 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        171 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        172 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        173 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        174 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_176(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        178 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_170(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_42(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_171(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_172(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_172(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_173(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_173(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_174(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u16, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_175(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_13(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_176(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_177(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_170(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_178(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_179(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<65>(input)?.1)
}

pub(crate) fn skip_type_180(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_181(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_182(input, child)
}

pub(crate) fn skip_type_182(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_41(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_183(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_185(input, child)
}

pub(crate) fn skip_type_184(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_185(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_184(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_186(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_187(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_187(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_188(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_187(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_149(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_149(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_188(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_187(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_149(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_188(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_189(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_190(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_189(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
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

pub(crate) fn skip_type_190(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_191(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_149(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        4 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_192(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_149(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_84(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_149(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_84(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_167(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_193(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_84(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_194(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_51(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_195(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_196(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_196(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_196(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_196(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_196(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_197(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_198(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_198(cur, child)?;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        10 => {
            let _ = depth;
            Ok(rest)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_198(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_90(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_199(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_200(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_200(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_200(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_201(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_201(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_328(input, child)
}

pub(crate) fn skip_type_202(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_203(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_204(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_205(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_206(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_19(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_207(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_208(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_209(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_147(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_210(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_211(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_212(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_213(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_214(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_215(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_216(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_217(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_218(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_219(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_220(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_221(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_222(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_223(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_224(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_225(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_226(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_227(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_228(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_229(cur, child)?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_230(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_231(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_232(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_233(cur, child)?;
            Ok(cur)
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_234(cur, child)?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_235(cur, child)?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_236(cur, child)?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_237(cur, child)?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_238(cur, child)?;
            Ok(cur)
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_239(cur, child)?;
            Ok(cur)
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_240(cur, child)?;
            Ok(cur)
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_241(cur, child)?;
            Ok(cur)
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_242(cur, child)?;
            Ok(cur)
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_243(cur, child)?;
            Ok(cur)
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_244(cur, child)?;
            Ok(cur)
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_245(cur, child)?;
            Ok(cur)
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_246(cur, child)?;
            Ok(cur)
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_247(cur, child)?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_248(cur, child)?;
            Ok(cur)
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_249(cur, child)?;
            Ok(cur)
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_250(cur, child)?;
            Ok(cur)
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_251(cur, child)?;
            Ok(cur)
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_252(cur, child)?;
            Ok(cur)
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_253(cur, child)?;
            Ok(cur)
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_254(cur, child)?;
            Ok(cur)
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_255(cur, child)?;
            Ok(cur)
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_256(cur, child)?;
            Ok(cur)
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_257(cur, child)?;
            Ok(cur)
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_258(cur, child)?;
            Ok(cur)
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_259(cur, child)?;
            Ok(cur)
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_260(cur, child)?;
            Ok(cur)
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_261(cur, child)?;
            Ok(cur)
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_262(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_157(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_179(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_263(cur, child)?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_264(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_265(cur, child)?;
            Ok(cur)
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_266(cur, child)?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_267(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_268(cur, child)?;
            Ok(cur)
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_269(cur, child)?;
            Ok(cur)
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_270(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_271(cur, child)?;
            Ok(cur)
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_272(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_273(cur, child)?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_274(cur, child)?;
            Ok(cur)
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_275(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_276(cur, child)?;
            Ok(cur)
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_277(cur, child)?;
            Ok(cur)
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_278(cur, child)?;
            Ok(cur)
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_279(cur, child)?;
            Ok(cur)
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_280(cur, child)?;
            Ok(cur)
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_281(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_282(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_283(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_284(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_285(cur, child)?;
            Ok(cur)
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_286(cur, child)?;
            Ok(cur)
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_287(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_288(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_289(cur, child)?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_290(cur, child)?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_291(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_292(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_293(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_294(cur, child)?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_295(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_296(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_297(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_298(cur, child)?;
            Ok(cur)
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_299(cur, child)?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_300(cur, child)?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_301(cur, child)?;
            Ok(cur)
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_302(cur, child)?;
            Ok(cur)
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_303(cur, child)?;
            Ok(cur)
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_304(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_305(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_306(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_307(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_308(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_309(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_310(cur, child)?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_311(cur, child)?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_312(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_313(cur, child)?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_314(cur, child)?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_315(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_316(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_317(cur, child)?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_318(cur, child)?;
            Ok(cur)
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_319(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_320(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_321(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_322(cur, child)?;
            Ok(cur)
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_323(cur, child)?;
            Ok(cur)
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_324(cur, child)?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_325(cur, child)?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_326(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        135 => {
            let _ = depth;
            Ok(rest)
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_327(cur, child)?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_326(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_203(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_204(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<1>(input)?.1)
}

pub(crate) fn skip_type_205(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<2>(input)?.1)
}

pub(crate) fn skip_type_206(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<3>(input)?.1)
}

pub(crate) fn skip_type_207(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<5>(input)?.1)
}

pub(crate) fn skip_type_208(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<6>(input)?.1)
}

pub(crate) fn skip_type_209(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<7>(input)?.1)
}

pub(crate) fn skip_type_210(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<9>(input)?.1)
}

pub(crate) fn skip_type_211(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<10>(input)?.1)
}

pub(crate) fn skip_type_212(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<11>(input)?.1)
}

pub(crate) fn skip_type_213(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<12>(input)?.1)
}

pub(crate) fn skip_type_214(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<13>(input)?.1)
}

pub(crate) fn skip_type_215(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<14>(input)?.1)
}

pub(crate) fn skip_type_216(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<15>(input)?.1)
}

pub(crate) fn skip_type_217(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<16>(input)?.1)
}

pub(crate) fn skip_type_218(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<17>(input)?.1)
}

pub(crate) fn skip_type_219(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<18>(input)?.1)
}

pub(crate) fn skip_type_220(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<19>(input)?.1)
}

pub(crate) fn skip_type_221(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<21>(input)?.1)
}

pub(crate) fn skip_type_222(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<22>(input)?.1)
}

pub(crate) fn skip_type_223(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<23>(input)?.1)
}

pub(crate) fn skip_type_224(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<24>(input)?.1)
}

pub(crate) fn skip_type_225(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<25>(input)?.1)
}

pub(crate) fn skip_type_226(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<26>(input)?.1)
}

pub(crate) fn skip_type_227(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<27>(input)?.1)
}

pub(crate) fn skip_type_228(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<28>(input)?.1)
}

pub(crate) fn skip_type_229(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<29>(input)?.1)
}

pub(crate) fn skip_type_230(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<30>(input)?.1)
}

pub(crate) fn skip_type_231(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<31>(input)?.1)
}

pub(crate) fn skip_type_232(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<33>(input)?.1)
}

pub(crate) fn skip_type_233(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<34>(input)?.1)
}

pub(crate) fn skip_type_234(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<35>(input)?.1)
}

pub(crate) fn skip_type_235(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<36>(input)?.1)
}

pub(crate) fn skip_type_236(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<37>(input)?.1)
}

pub(crate) fn skip_type_237(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<38>(input)?.1)
}

pub(crate) fn skip_type_238(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<39>(input)?.1)
}

pub(crate) fn skip_type_239(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<40>(input)?.1)
}

pub(crate) fn skip_type_240(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<41>(input)?.1)
}

pub(crate) fn skip_type_241(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<42>(input)?.1)
}

pub(crate) fn skip_type_242(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<43>(input)?.1)
}

pub(crate) fn skip_type_243(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<44>(input)?.1)
}

pub(crate) fn skip_type_244(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<45>(input)?.1)
}

pub(crate) fn skip_type_245(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<46>(input)?.1)
}

pub(crate) fn skip_type_246(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<47>(input)?.1)
}

pub(crate) fn skip_type_247(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<48>(input)?.1)
}

pub(crate) fn skip_type_248(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<49>(input)?.1)
}

pub(crate) fn skip_type_249(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<50>(input)?.1)
}

pub(crate) fn skip_type_250(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<51>(input)?.1)
}

pub(crate) fn skip_type_251(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<52>(input)?.1)
}

pub(crate) fn skip_type_252(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<53>(input)?.1)
}

pub(crate) fn skip_type_253(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<54>(input)?.1)
}

pub(crate) fn skip_type_254(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<55>(input)?.1)
}

pub(crate) fn skip_type_255(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<56>(input)?.1)
}

pub(crate) fn skip_type_256(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<57>(input)?.1)
}

pub(crate) fn skip_type_257(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<58>(input)?.1)
}

pub(crate) fn skip_type_258(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<59>(input)?.1)
}

pub(crate) fn skip_type_259(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<60>(input)?.1)
}

pub(crate) fn skip_type_260(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<61>(input)?.1)
}

pub(crate) fn skip_type_261(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<62>(input)?.1)
}

pub(crate) fn skip_type_262(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<63>(input)?.1)
}

pub(crate) fn skip_type_263(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<66>(input)?.1)
}

pub(crate) fn skip_type_264(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<67>(input)?.1)
}

pub(crate) fn skip_type_265(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<68>(input)?.1)
}

pub(crate) fn skip_type_266(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<69>(input)?.1)
}

pub(crate) fn skip_type_267(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<70>(input)?.1)
}

pub(crate) fn skip_type_268(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<71>(input)?.1)
}

pub(crate) fn skip_type_269(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<72>(input)?.1)
}

pub(crate) fn skip_type_270(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<73>(input)?.1)
}

pub(crate) fn skip_type_271(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<74>(input)?.1)
}

pub(crate) fn skip_type_272(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<75>(input)?.1)
}

pub(crate) fn skip_type_273(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<76>(input)?.1)
}

pub(crate) fn skip_type_274(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<77>(input)?.1)
}

pub(crate) fn skip_type_275(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<78>(input)?.1)
}

pub(crate) fn skip_type_276(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<79>(input)?.1)
}

pub(crate) fn skip_type_277(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<80>(input)?.1)
}

pub(crate) fn skip_type_278(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<81>(input)?.1)
}

pub(crate) fn skip_type_279(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<82>(input)?.1)
}

pub(crate) fn skip_type_280(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<83>(input)?.1)
}

pub(crate) fn skip_type_281(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<84>(input)?.1)
}

pub(crate) fn skip_type_282(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<85>(input)?.1)
}

pub(crate) fn skip_type_283(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<86>(input)?.1)
}

pub(crate) fn skip_type_284(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<87>(input)?.1)
}

pub(crate) fn skip_type_285(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<88>(input)?.1)
}

pub(crate) fn skip_type_286(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<89>(input)?.1)
}

pub(crate) fn skip_type_287(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<90>(input)?.1)
}

pub(crate) fn skip_type_288(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<91>(input)?.1)
}

pub(crate) fn skip_type_289(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<92>(input)?.1)
}

pub(crate) fn skip_type_290(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<93>(input)?.1)
}

pub(crate) fn skip_type_291(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<94>(input)?.1)
}

pub(crate) fn skip_type_292(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<95>(input)?.1)
}

pub(crate) fn skip_type_293(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<96>(input)?.1)
}

pub(crate) fn skip_type_294(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<97>(input)?.1)
}

pub(crate) fn skip_type_295(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<98>(input)?.1)
}

pub(crate) fn skip_type_296(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<99>(input)?.1)
}

pub(crate) fn skip_type_297(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<100>(input)?.1)
}

pub(crate) fn skip_type_298(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<101>(input)?.1)
}

pub(crate) fn skip_type_299(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<102>(input)?.1)
}

pub(crate) fn skip_type_300(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<103>(input)?.1)
}

pub(crate) fn skip_type_301(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<104>(input)?.1)
}

pub(crate) fn skip_type_302(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<105>(input)?.1)
}

pub(crate) fn skip_type_303(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<106>(input)?.1)
}

pub(crate) fn skip_type_304(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<107>(input)?.1)
}

pub(crate) fn skip_type_305(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<108>(input)?.1)
}

pub(crate) fn skip_type_306(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<109>(input)?.1)
}

pub(crate) fn skip_type_307(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<110>(input)?.1)
}

pub(crate) fn skip_type_308(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<111>(input)?.1)
}

pub(crate) fn skip_type_309(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<112>(input)?.1)
}

pub(crate) fn skip_type_310(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<113>(input)?.1)
}

pub(crate) fn skip_type_311(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<114>(input)?.1)
}

pub(crate) fn skip_type_312(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<115>(input)?.1)
}

pub(crate) fn skip_type_313(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<116>(input)?.1)
}

pub(crate) fn skip_type_314(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<117>(input)?.1)
}

pub(crate) fn skip_type_315(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<118>(input)?.1)
}

pub(crate) fn skip_type_316(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<119>(input)?.1)
}

pub(crate) fn skip_type_317(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<120>(input)?.1)
}

pub(crate) fn skip_type_318(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<121>(input)?.1)
}

pub(crate) fn skip_type_319(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<122>(input)?.1)
}

pub(crate) fn skip_type_320(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<123>(input)?.1)
}

pub(crate) fn skip_type_321(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<124>(input)?.1)
}

pub(crate) fn skip_type_322(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<125>(input)?.1)
}

pub(crate) fn skip_type_323(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<126>(input)?.1)
}

pub(crate) fn skip_type_324(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<127>(input)?.1)
}

pub(crate) fn skip_type_325(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<128>(input)?.1)
}

pub(crate) fn skip_type_326(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_327(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_328(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_202(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_329(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_330(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_71(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_72(cur, child)?;
            Ok(cur)
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_34(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_56(cur, child)?;
            Ok(cur)
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_333(cur, child)?;
            Ok(cur)
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_95(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_334(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_45(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_336(cur, child)?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_337(cur, child)?;
            Ok(cur)
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_79(cur, child)?;
            Ok(cur)
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_170(cur, child)?;
            cur = skip_type_73(cur, child)?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_338(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_96(cur, child)?;
            Ok(cur)
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_79(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_330(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_332(input, child)
}

pub(crate) fn skip_type_331(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_332(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_331(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_333(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_334(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_335(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_335(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<16>(input)?.1)
}

pub(crate) fn skip_type_336(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_170(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_337(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    skip_type_334(input, depth)
}

pub(crate) fn skip_type_338(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_341(input, child)
}

pub(crate) fn skip_type_339(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_340(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_340(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_341(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_339(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_342(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_343(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_344(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_344(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_345(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_349(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_353(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_354(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_345(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_346(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_347(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_346(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_347(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_348(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_348(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_349(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_346(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_350(rest, child)?;
    rest = skip_type_352(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_350(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_351(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_351(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_51(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_352(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_353(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_346(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_350(rest, child)?;
    rest = skip_type_352(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_354(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_346(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_350(rest, child)?;
    rest = skip_type_355(rest, child)?;
    rest = skip_type_352(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_355(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_356(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_356(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_357(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_357(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_358(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_111(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_111(cur, child)?;
            cur = skip_type_359(cur, child)?;
            cur = skip_type_359(cur, child)?;
            cur = skip_type_360(cur, child)?;
            cur = skip_type_355(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_111(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_111(cur, child)?;
            cur = skip_type_359(cur, child)?;
            cur = skip_type_359(cur, child)?;
            cur = skip_type_360(cur, child)?;
            cur = skip_type_355(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_111(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_111(cur, child)?;
            cur = skip_type_359(cur, child)?;
            cur = skip_type_359(cur, child)?;
            cur = skip_type_360(cur, child)?;
            cur = skip_type_355(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_362(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_359(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_111(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_360(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_361(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_361(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_51(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_362(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_54(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_363(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_111(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_113(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_364(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_365(cur, child)?;
            cur = skip_type_371(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_373(cur, child)?;
            cur = skip_type_371(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_365(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_367(rest, child)?;
    rest = skip_type_366(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_366(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_232(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_367(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_368(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_368(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_369(rest, child)?;
    rest = skip_type_370(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_369(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_370(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_371(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_372(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_372(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_157(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_157(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_179(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_373(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_374(rest, child)?;
    rest = skip_type_366(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_374(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_375(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_369(rest, child)?;
    rest = skip_type_369(rest, child)?;
    rest = skip_type_369(rest, child)?;
    rest = skip_type_376(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_375(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_376(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_369(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_377(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_378(cur, child)?;
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_378(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_149(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_379(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_380(cur, child)?;
            cur = skip_type_380(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_382(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_382(cur, child)?;
            cur = skip_type_383(cur, child)?;
            Ok(cur)
        }
        5 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_380(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_381(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_381(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<4>(input)?.1)
}

pub(crate) fn skip_type_382(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_383(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(crate::codec::take_chunk::<8>(input)?.1)
}

pub(crate) fn skip_type_384(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_13(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_13(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_13(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_12(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_12(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            cur = skip_type_12(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_385(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_386(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_387(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_388(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_176(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_390(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_388(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_389(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_389(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_390(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_391(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_392(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            cur = skip_type_392(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_394(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_394(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_392(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_405(input, child)
}

pub(crate) fn skip_type_393(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_394(rest, child)?;
    rest = skip_type_403(rest, child)?;
    rest = skip_type_404(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_394(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_395(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_400(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_402(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_395(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_123(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_396(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_397(rest, child)?;
    rest = skip_type_399(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_396(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_397(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_398(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_398(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_167(input, child)
}

pub(crate) fn skip_type_399(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_396(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_400(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_123(rest, child)?;
    rest = skip_type_401(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_396(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_397(rest, child)?;
    rest = skip_type_399(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_401(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_396(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_402(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_395(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_400(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_403(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_157(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_157(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_179(cur, child)?;
            Ok(cur)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_404(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_405(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_393(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_406(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_407(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_407(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_411(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_411(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_411(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_407(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_408(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_410(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_410(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_408(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_409(rest, child)?;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_409(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        1 => {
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

pub(crate) fn skip_type_410(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_157(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_411(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_412(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_369(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_412(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_167(input, child)
}

pub(crate) fn skip_type_416(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_436(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_419(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_420(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_421(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_422(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_423(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_424(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_424(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    Ok(crate::codec::decode_era(input, depth)?.1)
}

pub(crate) fn skip_type_425(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_130(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_426(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_429(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_166(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_430(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_431(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_432(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_433(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub(crate) fn skip_type_434(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_435(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_435(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_436(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_445(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_147(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_446(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_446(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_449(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_147(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_452(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_453(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_453(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_454(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_455(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_456(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_454(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_455(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_456(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_459(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_460(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_460(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = (input, depth);
    Err(DecodeError::Malformed)
}

pub(crate) fn skip_type_465(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_471(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_337(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_474(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_471(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_490(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_42(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_495(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_69(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_499(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_500(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_10(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_504(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_507(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_509(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_513(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_516(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_176(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_518(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_176(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_526(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_334(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_534(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_546(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_75(rest, child)?;
    rest = skip_type_547(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_547(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_548(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_548(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_75(rest, child)?;
    rest = skip_type_549(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_549(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_75(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_572(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_573(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_573(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_88(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_574(rest, child)?;
    rest = skip_type_196(rest, child)?;
    rest = skip_type_188(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_574(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_575(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_575(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub(crate) fn skip_type_581(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_90(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_585(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_596(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_605(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_606(rest, child)?;
    rest = skip_type_606(rest, child)?;
    rest = skip_type_607(rest, child)?;
    rest = skip_type_608(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_606(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_54(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_607(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_109(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_608(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_609(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_609(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(crate::codec::take_chunk::<256>(input)?.1)
}

pub(crate) fn skip_type_610(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_611(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_611(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_611(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_611(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_611(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_608(rest, child)?;
    rest = skip_type_607(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_613(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_608(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_111(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_614(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_614(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_147(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_637(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_653(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_656(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_157(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_657(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_657(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_653(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_660(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_656(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_678(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_147(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_689(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_690(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_690(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_19(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_730(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_732(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_52(rest, child)?;
    rest = skip_type_52(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_731(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u16, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_732(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_733(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_733(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_734(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_734(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_735(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_735(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_13(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_738(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_730(rest, child)?;
    rest = skip_type_739(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_739(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_740(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_740(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u64, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_742(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_504(rest, child)?;
    rest = skip_type_507(rest, child)?;
    rest = skip_type_743(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_172(rest, child)?;
    rest = skip_type_172(rest, child)?;
    rest = skip_type_174(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_743(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_744(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_744(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_740(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_747(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_504(rest, child)?;
    rest = skip_type_507(rest, child)?;
    rest = skip_type_743(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_731(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_174(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_749(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_750(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_750(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_751(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_751(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_752(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_752(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    for _ in 0..2_usize {
        rest = skip_type_42(rest, child)?;
    }
    Ok(rest)
}

pub(crate) fn skip_type_754(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_755(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_755(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_751(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_69(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_761(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_383(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_763(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_764(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_764(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_765(rest, child)?;
    rest = skip_type_765(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_767(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_69(rest, child)?;
    rest = skip_type_334(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_765(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_766(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_766(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u8, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_767(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u128, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub(crate) fn skip_type_769(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_770(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_770(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_765(rest, child)?;
    rest = skip_type_765(rest, child)?;
    rest = skip_type_69(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_767(rest, child)?;
    rest = skip_type_334(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_167(rest, child)?;
    rest = skip_type_167(rest, child)?;
    rest = skip_type_771(rest, child)?;
    rest = skip_type_773(rest, child)?;
    rest = skip_type_500(rest, child)?;
    rest = skip_type_500(rest, child)?;
    rest = skip_type_774(rest, child)?;
    rest = skip_type_175(rest, child)?;
    rest = skip_type_775(rest, child)?;
    rest = skip_type_776(rest, child)?;
    rest = skip_type_776(rest, child)?;
    rest = skip_type_776(rest, child)?;
    rest = skip_type_776(rest, child)?;
    rest = skip_type_774(rest, child)?;
    rest = skip_type_175(rest, child)?;
    rest = skip_type_775(rest, child)?;
    rest = skip_type_777(rest, child)?;
    rest = skip_type_777(rest, child)?;
    rest = skip_type_778(rest, child)?;
    rest = skip_type_743(rest, child)?;
    rest = skip_type_775(rest, child)?;
    rest = skip_type_775(rest, child)?;
    rest = skip_type_775(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_771(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_772(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_772(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_509(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_773(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_504(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_774(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_174(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_775(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_740(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_776(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_731(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_777(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_166(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_778(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_779(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_779(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_166(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_806(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_765(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_809(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_810(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_810(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_174(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_13(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_767(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_166(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_761(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_815(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_816(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_816(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_166(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_818(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_815(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_822(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_824(input, child)
}

pub(crate) fn skip_type_823(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_740(rest, child)?;
    rest = skip_type_740(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_824(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_825(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_825(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_823(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_827(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_822(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_832(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_833(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_834(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_834(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_835(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_835(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_838(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_840(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_843(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_58(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_848(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_58(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_852(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_855(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_546(rest, child)?;
    rest = skip_type_75(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_860(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_75(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_862(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_864(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_865(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_865(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_866(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_866(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_867(rest, child)?;
        }
    }
    Ok(rest)
}

pub(crate) fn skip_type_867(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_868(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_868(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_869(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_869(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_9(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub(crate) fn skip_type_872(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_873(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_873(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub(crate) fn skip_type_881(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_41(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}
