//! Static-dispatch SCALE wire validators and skippers.

use crate::support::{self, DecodeError};
use bittensor_metadata::depth::Depth;

pub fn skip_type_0(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest) = support::take_chunk::<32>(input)?;
    Ok(rest)
}

pub fn skip_type_1(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<32>(input)?.1)
}

pub fn skip_type_2(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<1>(input)?.1)
}

pub fn skip_type_3(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_5(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_4(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<4>(input)?.1)
}

pub fn skip_type_5(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_8(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_6(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_7(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<8>(input)?.1)
}

pub fn skip_type_8(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_9(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<16>(input)?.1)
}

pub fn skip_type_10(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::decode_bool(input)?.1)
}

pub fn skip_type_11(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_12(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_12(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_13(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u64, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_14(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest) = support::take_chunk::<32>(input)?;
    Ok(rest)
}

pub fn skip_type_15(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (_, rest) = support::decode_bytes(input, depth)?;
    Ok(rest)
}

pub fn skip_type_16(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_17(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_17(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_18(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_18(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_19(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<4>(input)?.1)
}

pub fn skip_type_20(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_21(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_21(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_140(rest, child)?;
    rest = skip_type_22(rest, child)?;
    rest = skip_type_52(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_22(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_38(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_40(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_41(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_83(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_84(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_85(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_87(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_88(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_91(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_94(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_96(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_100(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_102(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_111(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_113(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_117(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_118(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_120(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_121(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_124(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_125(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_129(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_130(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_135(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_23(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_24(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_25(rest, child)?;
    rest = skip_type_26(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_25(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_26(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_27(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_28(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_19(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_29(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_30(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_31(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_32(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_33(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_34(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_35(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_36(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_37(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_37(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_38(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_39(cur, child)?;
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

pub fn skip_type_39(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_40(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_41(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_45(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_48(cur, child)?;
            Ok(cur)
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_47(cur, child)?;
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
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_50(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_50(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_45(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_45(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_45(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_52(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_53(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_57(cur, child)?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_45(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_45(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_45(cur, child)?;
            cur = skip_type_58(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        134 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        135 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        136 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_70(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_59(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        146 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_72(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        150 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_73(cur, child)?;
            Ok(cur)
        }
        155 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        158 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_74(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        162 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        164 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        165 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        166 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_76(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_27(cur, child)?;
            Ok(cur)
        }
        167 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_77(cur, child)?;
            Ok(cur)
        }
        168 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        169 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_78(cur, child)?;
            Ok(cur)
        }
        170 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        171 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        172 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        173 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_75(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        174 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        175 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_81(cur, child)?;
            cur = skip_type_81(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        176 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        177 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        178 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        179 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        180 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_82(cur, child)?;
            Ok(cur)
        }
        181 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        182 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        183 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        184 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        185 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_42(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest) = support::take_chunk::<2>(input)?;
    Ok(rest)
}

pub fn skip_type_43(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<2>(input)?.1)
}

pub fn skip_type_44(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_45(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest) = support::take_chunk::<2>(input)?;
    Ok(rest)
}

pub fn skip_type_46(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<2>(input)?.1)
}

pub fn skip_type_47(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_43(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_48(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_49(cur, child)?;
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

pub fn skip_type_49(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_50(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_51(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_51(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_52(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_53(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_54(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u16, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_55(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest) = support::take_chunk::<20>(input)?;
    Ok(rest)
}

pub fn skip_type_56(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<20>(input)?.1)
}

pub fn skip_type_57(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_58(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_44(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_59(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_70(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_71(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_71(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_72(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_73(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_74(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_75(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_76(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_77(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_78(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_79(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_79(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_80(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_81(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_82(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_83(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_48(cur, child)?;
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

pub fn skip_type_84(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_81(cur, child)?;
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
            cur = skip_type_48(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_85(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_86(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_86(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_48(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_86(cur, child)?;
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

pub fn skip_type_86(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_87(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_88(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_48(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            cur = skip_type_90(cur, child)?;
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

pub fn skip_type_89(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_90(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_91(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_92(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_93(cur, child)?;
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

pub fn skip_type_92(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_93(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_94(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_95(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_95(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_96(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_97(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_98(cur, child)?;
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
            cur = skip_type_0(cur, child)?;
            cur = skip_type_36(cur, child)?;
            cur = skip_type_36(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_99(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        27 => {
            let _ = depth;
            Ok(rest)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_99(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        29 => {
            let _ = depth;
            Ok(rest)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_36(cur, child)?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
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
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_97(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_98(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_99(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_100(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_101(cur, child)?;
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

pub fn skip_type_101(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_102(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_103(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_103(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_104(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_105(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_109(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_110(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_104(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_105(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_106(cur, child)?;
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
            cur = skip_type_107(cur, child)?;
            Ok(cur)
        }
        14 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_106(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_107(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_108(input, child)
}

pub fn skip_type_108(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    let (_, rest) = support::decode_str(input)?;
    Ok(rest)
}

pub fn skip_type_109(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_110(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_105(cur, child)?;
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

pub fn skip_type_111(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_112(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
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

pub fn skip_type_112(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_52(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_113(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_114(cur, child)?;
            Ok(cur)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_114(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest) = support::take_chunk::<32>(input)?;
    Ok(rest)
}

pub fn skip_type_116(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_117(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_74(cur, child)?;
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

pub fn skip_type_118(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_119(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_119(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_120(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_121(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_122(cur, child)?;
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

pub fn skip_type_122(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_124(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_125(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_126(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_127(cur, child)?;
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
            cur = skip_type_128(cur, child)?;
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

pub fn skip_type_126(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_127(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_128(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_129(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_130(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_131(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_131(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_132(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_132(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_131(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_131(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_131(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_131(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_134(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_134(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_131(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_132(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_133(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_133(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_134(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_135(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_136(cur, child)?;
            cur = skip_type_136(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_137(cur, child)?;
            cur = skip_type_137(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_138(cur, child)?;
            cur = skip_type_138(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_139(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_136(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_137(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_138(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_139(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_140(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_141(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_89(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_142(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_143(rest, child)?;
    rest = skip_type_107(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_143(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u32, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_144(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_145(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_146(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_148(cur, child)?;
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

pub fn skip_type_146(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_147(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_147(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_148(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_149(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_150(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_150(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_151(rest, child)?;
    rest = skip_type_151(rest, child)?;
    rest = skip_type_151(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_151(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_152(rest, child)?;
    rest = skip_type_152(rest, child)?;
    rest = skip_type_152(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_152(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_153(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_154(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_154(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_155(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_156(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_107(rest, child)?;
    rest = skip_type_107(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_157(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_157(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_158(input, child)
}

pub fn skip_type_158(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_159(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_159(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_160(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<8>(input)?.1)
}

pub fn skip_type_161(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_162(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_145(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_163(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_164(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_179(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_185(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_203(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_208(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_209(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_211(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_212(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_214(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_216(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_346(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_368(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_369(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_384(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_389(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_390(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_406(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_408(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_413(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_416(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_420(cur, child)?;
            Ok(cur)
        }
        33 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_434(cur, child)?;
            Ok(cur)
        }
        34 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_440(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_444(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_163(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_164(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_165(cur, child)?;
            cur = skip_type_178(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_165(cur, child)?;
            cur = skip_type_178(cur, child)?;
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

pub fn skip_type_165(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_166(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_166(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_167(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_175(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_167(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_174(rest, child)?;
    rest = skip_type_174(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_168(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_169(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_170(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_172(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_173(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_170(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_171(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_171(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<64>(input)?.1)
}

pub fn skip_type_172(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (_, rest) = support::decode_bytes(input, depth)?;
    Ok(rest)
}

pub fn skip_type_173(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_37(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_174(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_168(rest, child)?;
    rest = skip_type_169(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_175(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    skip_type_167(input, depth)
}

pub fn skip_type_178(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = (input, depth);
    Err(DecodeError::Malformed)
}

pub fn skip_type_179(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_183(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_184(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_180(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_181(cur, child)?;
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
            cur = skip_type_56(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_181(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(input)
}

pub fn skip_type_182(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u64, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_183(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_184(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_185(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_53(cur, child)?;
            cur = skip_type_187(cur, child)?;
            cur = skip_type_191(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_53(cur, child)?;
            cur = skip_type_52(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_192(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_193(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_9(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_9(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_9(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        152 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_194(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_194(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        200 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_47(cur, child)?;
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
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_50(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_70(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_195(cur, child)?;
            Ok(cur)
        }
        179 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_119(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_196(cur, child)?;
            cur = skip_type_57(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_192(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_192(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_197(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_199(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        130 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_119(cur, child)?;
            Ok(cur)
        }
        180 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_119(cur, child)?;
            cur = skip_type_10(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            Ok(cur)
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_44(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            cur = skip_type_76(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        167 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_44(cur, child)?;
            cur = skip_type_76(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        160 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        168 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        175 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_76(cur, child)?;
            cur = skip_type_75(cur, child)?;
            Ok(cur)
        }
        176 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        177 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_81(cur, child)?;
            cur = skip_type_81(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_76(cur, child)?;
            Ok(cur)
        }
        169 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_77(cur, child)?;
            Ok(cur)
        }
        170 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        171 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        172 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        173 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        174 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_192(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        178 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        181 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        182 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_202(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        201 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_186(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_187(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_188(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_188(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_189(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_189(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_190(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u16, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_191(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_192(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_193(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_186(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_194(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_195(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<65>(input)?.1)
}

pub fn skip_type_196(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_197(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_198(input, child)
}

pub fn skip_type_198(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_199(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_201(input, child)
}

pub fn skip_type_200(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_201(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_200(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_202(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_203(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_204(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_162(cur, child)?;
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
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_204(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_162(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_162(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_205(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_204(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_162(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_205(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_206(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_207(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_206(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_207(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_208(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_162(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        4 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_209(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_210(cur, child)?;
            cur = skip_type_162(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_210(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_86(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_210(cur, child)?;
            cur = skip_type_162(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_210(cur, child)?;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_12(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_86(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_183(cur, child)?;
            cur = skip_type_1(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_210(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_86(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_211(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_52(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_212(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_213(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_162(cur, child)?;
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
            cur = skip_type_213(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_162(cur, child)?;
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
            cur = skip_type_213(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_1(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_213(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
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
            cur = skip_type_89(cur, child)?;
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

pub fn skip_type_213(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_89(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_214(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_215(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_92(cur, child)?;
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
            cur = skip_type_92(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_215(cur, child)?;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        10 => {
            let _ = depth;
            Ok(rest)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_92(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_215(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_92(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_216(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_217(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_217(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_217(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_218(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_218(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_345(input, child)
}

pub fn skip_type_219(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_220(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_221(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_222(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_223(cur, child)?;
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
            cur = skip_type_224(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_225(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_226(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_160(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_227(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_228(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_229(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_230(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_231(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_232(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_233(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_234(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_235(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_236(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_237(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_56(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_238(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_239(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_240(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_241(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_242(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_243(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_244(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_245(cur, child)?;
            Ok(cur)
        }
        30 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_246(cur, child)?;
            Ok(cur)
        }
        31 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_247(cur, child)?;
            Ok(cur)
        }
        32 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_248(cur, child)?;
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
            cur = skip_type_249(cur, child)?;
            Ok(cur)
        }
        35 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_250(cur, child)?;
            Ok(cur)
        }
        36 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_251(cur, child)?;
            Ok(cur)
        }
        37 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_252(cur, child)?;
            Ok(cur)
        }
        38 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_253(cur, child)?;
            Ok(cur)
        }
        39 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_254(cur, child)?;
            Ok(cur)
        }
        40 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_255(cur, child)?;
            Ok(cur)
        }
        41 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_256(cur, child)?;
            Ok(cur)
        }
        42 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_257(cur, child)?;
            Ok(cur)
        }
        43 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_258(cur, child)?;
            Ok(cur)
        }
        44 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_259(cur, child)?;
            Ok(cur)
        }
        45 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_260(cur, child)?;
            Ok(cur)
        }
        46 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_261(cur, child)?;
            Ok(cur)
        }
        47 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_262(cur, child)?;
            Ok(cur)
        }
        48 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_263(cur, child)?;
            Ok(cur)
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_264(cur, child)?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_265(cur, child)?;
            Ok(cur)
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_266(cur, child)?;
            Ok(cur)
        }
        52 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_267(cur, child)?;
            Ok(cur)
        }
        53 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_268(cur, child)?;
            Ok(cur)
        }
        54 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_269(cur, child)?;
            Ok(cur)
        }
        55 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_270(cur, child)?;
            Ok(cur)
        }
        56 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_271(cur, child)?;
            Ok(cur)
        }
        57 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_272(cur, child)?;
            Ok(cur)
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_273(cur, child)?;
            Ok(cur)
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_274(cur, child)?;
            Ok(cur)
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_275(cur, child)?;
            Ok(cur)
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_276(cur, child)?;
            Ok(cur)
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_277(cur, child)?;
            Ok(cur)
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_278(cur, child)?;
            Ok(cur)
        }
        64 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_279(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_171(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_195(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_280(cur, child)?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_281(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_282(cur, child)?;
            Ok(cur)
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_283(cur, child)?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_284(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_285(cur, child)?;
            Ok(cur)
        }
        73 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_286(cur, child)?;
            Ok(cur)
        }
        74 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_287(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_288(cur, child)?;
            Ok(cur)
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_289(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_290(cur, child)?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_291(cur, child)?;
            Ok(cur)
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_292(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_293(cur, child)?;
            Ok(cur)
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_294(cur, child)?;
            Ok(cur)
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_295(cur, child)?;
            Ok(cur)
        }
        83 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_296(cur, child)?;
            Ok(cur)
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_297(cur, child)?;
            Ok(cur)
        }
        85 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_298(cur, child)?;
            Ok(cur)
        }
        86 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_299(cur, child)?;
            Ok(cur)
        }
        87 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_300(cur, child)?;
            Ok(cur)
        }
        88 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_301(cur, child)?;
            Ok(cur)
        }
        89 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_302(cur, child)?;
            Ok(cur)
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_303(cur, child)?;
            Ok(cur)
        }
        91 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_304(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_305(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_306(cur, child)?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_307(cur, child)?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_308(cur, child)?;
            Ok(cur)
        }
        96 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_309(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_310(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_311(cur, child)?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_312(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_313(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_314(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_315(cur, child)?;
            Ok(cur)
        }
        103 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_316(cur, child)?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_317(cur, child)?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_318(cur, child)?;
            Ok(cur)
        }
        106 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_319(cur, child)?;
            Ok(cur)
        }
        107 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_320(cur, child)?;
            Ok(cur)
        }
        108 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_321(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_322(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_323(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_324(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_325(cur, child)?;
            Ok(cur)
        }
        113 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_326(cur, child)?;
            Ok(cur)
        }
        114 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_327(cur, child)?;
            Ok(cur)
        }
        115 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_328(cur, child)?;
            Ok(cur)
        }
        116 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_329(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_330(cur, child)?;
            Ok(cur)
        }
        118 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_331(cur, child)?;
            Ok(cur)
        }
        119 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_332(cur, child)?;
            Ok(cur)
        }
        120 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_333(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_334(cur, child)?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_335(cur, child)?;
            Ok(cur)
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_336(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_337(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_338(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_339(cur, child)?;
            Ok(cur)
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_340(cur, child)?;
            Ok(cur)
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_341(cur, child)?;
            Ok(cur)
        }
        129 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_342(cur, child)?;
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
            cur = skip_type_343(cur, child)?;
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
            cur = skip_type_344(cur, child)?;
            Ok(cur)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_343(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_220(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_221(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<1>(input)?.1)
}

pub fn skip_type_222(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<2>(input)?.1)
}

pub fn skip_type_223(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<3>(input)?.1)
}

pub fn skip_type_224(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<5>(input)?.1)
}

pub fn skip_type_225(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<6>(input)?.1)
}

pub fn skip_type_226(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<7>(input)?.1)
}

pub fn skip_type_227(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<9>(input)?.1)
}

pub fn skip_type_228(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<10>(input)?.1)
}

pub fn skip_type_229(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<11>(input)?.1)
}

pub fn skip_type_230(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<12>(input)?.1)
}

pub fn skip_type_231(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<13>(input)?.1)
}

pub fn skip_type_232(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<14>(input)?.1)
}

pub fn skip_type_233(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<15>(input)?.1)
}

pub fn skip_type_234(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<16>(input)?.1)
}

pub fn skip_type_235(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<17>(input)?.1)
}

pub fn skip_type_236(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<18>(input)?.1)
}

pub fn skip_type_237(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<19>(input)?.1)
}

pub fn skip_type_238(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<21>(input)?.1)
}

pub fn skip_type_239(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<22>(input)?.1)
}

pub fn skip_type_240(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<23>(input)?.1)
}

pub fn skip_type_241(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<24>(input)?.1)
}

pub fn skip_type_242(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<25>(input)?.1)
}

pub fn skip_type_243(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<26>(input)?.1)
}

pub fn skip_type_244(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<27>(input)?.1)
}

pub fn skip_type_245(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<28>(input)?.1)
}

pub fn skip_type_246(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<29>(input)?.1)
}

pub fn skip_type_247(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<30>(input)?.1)
}

pub fn skip_type_248(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<31>(input)?.1)
}

pub fn skip_type_249(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<33>(input)?.1)
}

pub fn skip_type_250(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<34>(input)?.1)
}

pub fn skip_type_251(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<35>(input)?.1)
}

pub fn skip_type_252(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<36>(input)?.1)
}

pub fn skip_type_253(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<37>(input)?.1)
}

pub fn skip_type_254(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<38>(input)?.1)
}

pub fn skip_type_255(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<39>(input)?.1)
}

pub fn skip_type_256(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<40>(input)?.1)
}

pub fn skip_type_257(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<41>(input)?.1)
}

pub fn skip_type_258(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<42>(input)?.1)
}

pub fn skip_type_259(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<43>(input)?.1)
}

pub fn skip_type_260(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<44>(input)?.1)
}

pub fn skip_type_261(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<45>(input)?.1)
}

pub fn skip_type_262(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<46>(input)?.1)
}

pub fn skip_type_263(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<47>(input)?.1)
}

pub fn skip_type_264(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<48>(input)?.1)
}

pub fn skip_type_265(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<49>(input)?.1)
}

pub fn skip_type_266(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<50>(input)?.1)
}

pub fn skip_type_267(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<51>(input)?.1)
}

pub fn skip_type_268(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<52>(input)?.1)
}

pub fn skip_type_269(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<53>(input)?.1)
}

pub fn skip_type_270(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<54>(input)?.1)
}

pub fn skip_type_271(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<55>(input)?.1)
}

pub fn skip_type_272(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<56>(input)?.1)
}

pub fn skip_type_273(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<57>(input)?.1)
}

pub fn skip_type_274(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<58>(input)?.1)
}

pub fn skip_type_275(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<59>(input)?.1)
}

pub fn skip_type_276(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<60>(input)?.1)
}

pub fn skip_type_277(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<61>(input)?.1)
}

pub fn skip_type_278(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<62>(input)?.1)
}

pub fn skip_type_279(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<63>(input)?.1)
}

pub fn skip_type_280(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<66>(input)?.1)
}

pub fn skip_type_281(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<67>(input)?.1)
}

pub fn skip_type_282(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<68>(input)?.1)
}

pub fn skip_type_283(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<69>(input)?.1)
}

pub fn skip_type_284(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<70>(input)?.1)
}

pub fn skip_type_285(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<71>(input)?.1)
}

pub fn skip_type_286(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<72>(input)?.1)
}

pub fn skip_type_287(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<73>(input)?.1)
}

pub fn skip_type_288(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<74>(input)?.1)
}

pub fn skip_type_289(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<75>(input)?.1)
}

pub fn skip_type_290(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<76>(input)?.1)
}

pub fn skip_type_291(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<77>(input)?.1)
}

pub fn skip_type_292(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<78>(input)?.1)
}

pub fn skip_type_293(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<79>(input)?.1)
}

pub fn skip_type_294(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<80>(input)?.1)
}

pub fn skip_type_295(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<81>(input)?.1)
}

pub fn skip_type_296(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<82>(input)?.1)
}

pub fn skip_type_297(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<83>(input)?.1)
}

pub fn skip_type_298(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<84>(input)?.1)
}

pub fn skip_type_299(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<85>(input)?.1)
}

pub fn skip_type_300(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<86>(input)?.1)
}

pub fn skip_type_301(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<87>(input)?.1)
}

pub fn skip_type_302(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<88>(input)?.1)
}

pub fn skip_type_303(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<89>(input)?.1)
}

pub fn skip_type_304(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<90>(input)?.1)
}

pub fn skip_type_305(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<91>(input)?.1)
}

pub fn skip_type_306(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<92>(input)?.1)
}

pub fn skip_type_307(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<93>(input)?.1)
}

pub fn skip_type_308(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<94>(input)?.1)
}

pub fn skip_type_309(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<95>(input)?.1)
}

pub fn skip_type_310(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<96>(input)?.1)
}

pub fn skip_type_311(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<97>(input)?.1)
}

pub fn skip_type_312(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<98>(input)?.1)
}

pub fn skip_type_313(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<99>(input)?.1)
}

pub fn skip_type_314(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<100>(input)?.1)
}

pub fn skip_type_315(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<101>(input)?.1)
}

pub fn skip_type_316(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<102>(input)?.1)
}

pub fn skip_type_317(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<103>(input)?.1)
}

pub fn skip_type_318(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<104>(input)?.1)
}

pub fn skip_type_319(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<105>(input)?.1)
}

pub fn skip_type_320(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<106>(input)?.1)
}

pub fn skip_type_321(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<107>(input)?.1)
}

pub fn skip_type_322(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<108>(input)?.1)
}

pub fn skip_type_323(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<109>(input)?.1)
}

pub fn skip_type_324(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<110>(input)?.1)
}

pub fn skip_type_325(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<111>(input)?.1)
}

pub fn skip_type_326(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<112>(input)?.1)
}

pub fn skip_type_327(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<113>(input)?.1)
}

pub fn skip_type_328(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<114>(input)?.1)
}

pub fn skip_type_329(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<115>(input)?.1)
}

pub fn skip_type_330(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<116>(input)?.1)
}

pub fn skip_type_331(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<117>(input)?.1)
}

pub fn skip_type_332(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<118>(input)?.1)
}

pub fn skip_type_333(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<119>(input)?.1)
}

pub fn skip_type_334(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<120>(input)?.1)
}

pub fn skip_type_335(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<121>(input)?.1)
}

pub fn skip_type_336(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<122>(input)?.1)
}

pub fn skip_type_337(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<123>(input)?.1)
}

pub fn skip_type_338(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<124>(input)?.1)
}

pub fn skip_type_339(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<125>(input)?.1)
}

pub fn skip_type_340(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<126>(input)?.1)
}

pub fn skip_type_341(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<127>(input)?.1)
}

pub fn skip_type_342(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<128>(input)?.1)
}

pub fn skip_type_343(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_344(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_345(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_219(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_346(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_347(cur, child)?;
            Ok(cur)
        }
        59 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_349(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_57(cur, child)?;
            Ok(cur)
        }
        138 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_352(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_47(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        97 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        23 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        24 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        25 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        26 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        60 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        27 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        28 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        93 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_47(cur, child)?;
            Ok(cur)
        }
        49 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        50 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        51 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        104 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_72(cur, child)?;
            Ok(cur)
        }
        111 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_73(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        58 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        139 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_34(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_57(cur, child)?;
            Ok(cur)
        }
        61 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        80 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_354(cur, child)?;
            Ok(cur)
        }
        62 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_97(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        63 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_355(cur, child)?;
            Ok(cur)
        }
        65 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        68 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_46(cur, child)?;
            Ok(cur)
        }
        69 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        70 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        67 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        66 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        71 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        72 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        75 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        76 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        77 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_357(cur, child)?;
            Ok(cur)
        }
        78 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        112 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        79 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        81 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_358(cur, child)?;
            Ok(cur)
        }
        82 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        100 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        102 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        143 => {
            let _ = depth;
            Ok(rest)
        }
        144 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        145 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        148 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        149 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        150 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        151 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        153 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        154 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        155 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        156 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        164 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        101 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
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
            cur = skip_type_80(cur, child)?;
            Ok(cur)
        }
        84 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        90 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        92 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        95 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        94 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        98 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        99 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_59(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_186(cur, child)?;
            cur = skip_type_74(cur, child)?;
            Ok(cur)
        }
        105 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        109 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        110 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        117 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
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
            cur = skip_type_42(cur, child)?;
            cur = skip_type_359(cur, child)?;
            Ok(cur)
        }
        121 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        122 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        128 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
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
            cur = skip_type_98(cur, child)?;
            Ok(cur)
        }
        123 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        124 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        125 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        126 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        127 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_80(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        131 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        132 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_36(cur, child)?;
            cur = skip_type_363(cur, child)?;
            cur = skip_type_36(cur, child)?;
            cur = skip_type_363(cur, child)?;
            Ok(cur)
        }
        133 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_99(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_364(cur, child)?;
            Ok(cur)
        }
        134 => {
            let _ = depth;
            Ok(rest)
        }
        135 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_99(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_364(cur, child)?;
            Ok(cur)
        }
        136 => {
            let _ = depth;
            Ok(rest)
        }
        137 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_36(cur, child)?;
            Ok(cur)
        }
        140 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        141 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        142 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_82(cur, child)?;
            Ok(cur)
        }
        157 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        158 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        160 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_367(cur, child)?;
            Ok(cur)
        }
        161 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        162 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        163 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_347(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_348(input, child)
}

pub fn skip_type_348(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_1(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_349(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_350(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_350(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_351(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_351(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_352(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_353(input, child)
}

pub fn skip_type_353(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_36(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_354(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_355(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_356(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_356(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<16>(input)?.1)
}

pub fn skip_type_357(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_186(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_358(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    skip_type_355(input, depth)
}

pub fn skip_type_359(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_362(input, child)
}

pub fn skip_type_360(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_361(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_361(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_362(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_360(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_363(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_364(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_366(input, child)
}

pub fn skip_type_365(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_36(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_366(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_365(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_367(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_368(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_369(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_370(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_370(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_371(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_375(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_379(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_380(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_371(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_372(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_373(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_372(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        1 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_373(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_374(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_374(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_375(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_372(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_376(rest, child)?;
    rest = skip_type_378(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_376(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_377(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_377(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_52(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_378(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_379(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_372(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_376(rest, child)?;
    rest = skip_type_378(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_380(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_372(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_376(rest, child)?;
    rest = skip_type_381(rest, child)?;
    rest = skip_type_378(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_381(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_382(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_382(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_383(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_383(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_384(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            cur = skip_type_381(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            cur = skip_type_381(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            cur = skip_type_381(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_388(cur, child)?;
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
            cur = skip_type_55(cur, child)?;
            cur = skip_type_119(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_385(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_114(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_386(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_387(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_387(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_52(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_388(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_55(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_389(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_114(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_390(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_391(cur, child)?;
            cur = skip_type_397(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_402(cur, child)?;
            cur = skip_type_397(cur, child)?;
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

pub fn skip_type_391(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_393(rest, child)?;
    rest = skip_type_392(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_392(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_249(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_393(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_394(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_394(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_395(rest, child)?;
    rest = skip_type_396(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_395(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_396(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_397(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_398(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_171(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_171(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_195(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_399(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_265(cur, child)?;
            cur = skip_type_310(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_363(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_400(cur, child)?;
            cur = skip_type_399(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_265(cur, child)?;
            cur = skip_type_310(cur, child)?;
            cur = skip_type_2(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_401(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_399(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_400(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_401(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_402(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_403(rest, child)?;
    rest = skip_type_392(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_403(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_404(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_395(rest, child)?;
    rest = skip_type_395(rest, child)?;
    rest = skip_type_395(rest, child)?;
    rest = skip_type_405(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_404(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_405(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_395(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_406(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_407(cur, child)?;
            cur = skip_type_81(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_143(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
            cur = skip_type_119(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_407(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_162(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_408(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_409(cur, child)?;
            cur = skip_type_409(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_411(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_411(cur, child)?;
            cur = skip_type_412(cur, child)?;
            Ok(cur)
        }
        5 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_409(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_410(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_410(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<4>(input)?.1)
}

pub fn skip_type_411(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_412(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(support::take_chunk::<8>(input)?.1)
}

pub fn skip_type_413(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_13(cur, child)?;
            cur = skip_type_414(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_13(cur, child)?;
            cur = skip_type_414(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_13(cur, child)?;
            cur = skip_type_414(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_414(cur, child)?;
            cur = skip_type_415(cur, child)?;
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
            cur = skip_type_180(cur, child)?;
            cur = skip_type_14(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_180(cur, child)?;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_12(cur, child)?;
            cur = skip_type_414(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_12(cur, child)?;
            cur = skip_type_414(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            cur = skip_type_12(cur, child)?;
            cur = skip_type_414(cur, child)?;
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

pub fn skip_type_414(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_415(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_416(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_417(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_192(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_419(cur, child)?;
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

pub fn skip_type_417(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_418(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_418(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_419(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_420(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_421(cur, child)?;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_421(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_423(cur, child)?;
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
            cur = skip_type_423(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_421(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_433(input, child)
}

pub fn skip_type_422(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_423(rest, child)?;
    rest = skip_type_432(rest, child)?;
    rest = skip_type_202(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_423(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_424(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_429(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_431(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_424(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_126(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_425(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_426(rest, child)?;
    rest = skip_type_428(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_425(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_426(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_427(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_427(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_183(input, child)
}

pub fn skip_type_428(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_425(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_429(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_126(rest, child)?;
    rest = skip_type_430(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_425(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_426(rest, child)?;
    rest = skip_type_428(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_430(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_425(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_431(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_424(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_429(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_432(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_171(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_171(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_195(cur, child)?;
            Ok(cur)
        }
        3 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_433(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_422(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_434(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_435(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_435(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_438(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_438(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_438(cur, child)?;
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

pub fn skip_type_435(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_436(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_437(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_437(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_436(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_134(rest, child)?;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_437(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_171(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_438(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_439(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_395(cur, child)?;
            cur = skip_type_43(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_439(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_183(input, child)
}

pub fn skip_type_440(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_436(cur, child)?;
            cur = skip_type_441(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_131(cur, child)?;
            cur = skip_type_400(cur, child)?;
            cur = skip_type_363(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_442(cur, child)?;
            cur = skip_type_436(cur, child)?;
            cur = skip_type_441(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_436(cur, child)?;
            cur = skip_type_441(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_132(cur, child)?;
            cur = skip_type_441(cur, child)?;
            Ok(cur)
        }
        8 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_132(cur, child)?;
            Ok(cur)
        }
        9 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_442(cur, child)?;
            cur = skip_type_132(cur, child)?;
            cur = skip_type_441(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_132(cur, child)?;
            cur = skip_type_441(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_132(cur, child)?;
            cur = skip_type_195(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_131(cur, child)?;
            cur = skip_type_400(cur, child)?;
            cur = skip_type_195(cur, child)?;
            cur = skip_type_399(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            Ok(cur)
        }
        13 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            cur = skip_type_15(cur, child)?;
            cur = skip_type_14(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_114(cur, child)?;
            cur = skip_type_385(cur, child)?;
            cur = skip_type_386(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_443(cur, child)?;
            cur = skip_type_131(cur, child)?;
            cur = skip_type_400(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_131(cur, child)?;
            cur = skip_type_400(cur, child)?;
            cur = skip_type_363(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_441(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_442(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_443(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_444(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        10 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        11 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_136(cur, child)?;
            Ok(cur)
        }
        12 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_137(cur, child)?;
            Ok(cur)
        }
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        15 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_138(cur, child)?;
            Ok(cur)
        }
        4 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_0(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            Ok(cur)
        }
        22 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            Ok(cur)
        }
        16 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        17 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_139(cur, child)?;
            Ok(cur)
        }
        21 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        18 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        19 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_42(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_7(cur, child)?;
            cur = skip_type_0(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_447(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_143(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_16(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_448(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_469(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_451(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_452(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_453(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_454(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_455(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_456(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_456(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    support::skip_era(input, depth)
}

pub fn skip_type_457(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_143(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_458(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_461(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_182(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_462(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_463(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_464(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_465(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_466(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth;
    Ok(input)
}

pub fn skip_type_467(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_468(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_468(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_469(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_470(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_448(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_471(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_52(input, child)
}

pub fn skip_type_472(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_99(rest, child)?;
    rest = skip_type_352(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_473(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_474(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_475(rest, child)?;
    rest = skip_type_57(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_475(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_34(input, child)
}

pub fn skip_type_476(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_477(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_480(input, child)
}

pub fn skip_type_478(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_479(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_479(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_480(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_478(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_481(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_483(input, child)
}

pub fn skip_type_482(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_483(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_482(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_484(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_490(input, child)
}

pub fn skip_type_485(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_486(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_486(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        14 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_487(cur, child)?;
            Ok(cur)
        }
        20 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_488(cur, child)?;
            Ok(cur)
        }
        29 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_489(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_487(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_488(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_489(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_490(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_485(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_491(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_494(input, child)
}

pub fn skip_type_492(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_493(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_493(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = (input, depth);
    Err(DecodeError::Malformed)
}

pub fn skip_type_494(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_492(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_495(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_496(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_497(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_500(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_50(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_501(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_358(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_502(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_504(input, child)
}

pub fn skip_type_503(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_358(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_504(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_505(input, child)
}

pub fn skip_type_505(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_506(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_506(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_503(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_508(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_358(rest, child)?;
    rest = skip_type_358(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_509(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    skip_type_59(input, depth)
}

pub fn skip_type_510(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_511(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_412(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_514(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_516(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_15(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_517(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_358(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_518(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_519(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_520(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_520(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_521(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_520(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_522(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_74(input, child)
}

pub fn skip_type_525(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_526(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_43(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_527(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_528(rest, child)?;
    rest = skip_type_516(rest, child)?;
    rest = skip_type_529(rest, child)?;
    rest = skip_type_529(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_528(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        24 => {
            let _ = depth;
            Ok(rest)
        }
        25 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_529(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_9(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_530(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_531(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_531(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_70(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_532(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_534(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_535(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_535(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_536(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_537(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_47(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_539(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_526(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_540(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_541(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_542(rest, child)?;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_542(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_543(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_2(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_544(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_77(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_545(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_547(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_44(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_549(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_550(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_550(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_552(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_553(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_553(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_192(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_554(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_555(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_555(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_192(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_556(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_557(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_558(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_559(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_559(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_560(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_560(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_561(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_562(input, child)
}

pub fn skip_type_562(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_563(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_563(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_355(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_564(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_355(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_565(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_566(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_567(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_568(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_570(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_572(input, child)
}

pub fn skip_type_571(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_572(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_571(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_573(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_196(rest, child)?;
    rest = skip_type_57(rest, child)?;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_575(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_44(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_576(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_183(input, child)
}

pub fn skip_type_578(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_43(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_579(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_81(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_583(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_76(rest, child)?;
    rest = skip_type_584(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_584(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_585(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_585(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_76(rest, child)?;
    rest = skip_type_586(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_586(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_76(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_587(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_183(input, child)
}

pub fn skip_type_588(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_78(input, child)
}

pub fn skip_type_590(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_591(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_592(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        24 => {
            let _ = depth;
            Ok(rest)
        }
        25 => {
            let _ = depth;
            Ok(rest)
        }
        26 => {
            let _ = depth;
            Ok(rest)
        }
        27 => {
            let _ = depth;
            Ok(rest)
        }
        28 => {
            let _ = depth;
            Ok(rest)
        }
        29 => {
            let _ = depth;
            Ok(rest)
        }
        30 => {
            let _ = depth;
            Ok(rest)
        }
        31 => {
            let _ = depth;
            Ok(rest)
        }
        32 => {
            let _ = depth;
            Ok(rest)
        }
        33 => {
            let _ = depth;
            Ok(rest)
        }
        34 => {
            let _ = depth;
            Ok(rest)
        }
        35 => {
            let _ = depth;
            Ok(rest)
        }
        36 => {
            let _ = depth;
            Ok(rest)
        }
        37 => {
            let _ = depth;
            Ok(rest)
        }
        38 => {
            let _ = depth;
            Ok(rest)
        }
        39 => {
            let _ = depth;
            Ok(rest)
        }
        40 => {
            let _ = depth;
            Ok(rest)
        }
        41 => {
            let _ = depth;
            Ok(rest)
        }
        42 => {
            let _ = depth;
            Ok(rest)
        }
        43 => {
            let _ = depth;
            Ok(rest)
        }
        44 => {
            let _ = depth;
            Ok(rest)
        }
        45 => {
            let _ = depth;
            Ok(rest)
        }
        46 => {
            let _ = depth;
            Ok(rest)
        }
        47 => {
            let _ = depth;
            Ok(rest)
        }
        48 => {
            let _ = depth;
            Ok(rest)
        }
        49 => {
            let _ = depth;
            Ok(rest)
        }
        50 => {
            let _ = depth;
            Ok(rest)
        }
        51 => {
            let _ = depth;
            Ok(rest)
        }
        52 => {
            let _ = depth;
            Ok(rest)
        }
        53 => {
            let _ = depth;
            Ok(rest)
        }
        54 => {
            let _ = depth;
            Ok(rest)
        }
        55 => {
            let _ = depth;
            Ok(rest)
        }
        56 => {
            let _ = depth;
            Ok(rest)
        }
        57 => {
            let _ = depth;
            Ok(rest)
        }
        58 => {
            let _ = depth;
            Ok(rest)
        }
        59 => {
            let _ = depth;
            Ok(rest)
        }
        60 => {
            let _ = depth;
            Ok(rest)
        }
        61 => {
            let _ = depth;
            Ok(rest)
        }
        62 => {
            let _ = depth;
            Ok(rest)
        }
        63 => {
            let _ = depth;
            Ok(rest)
        }
        64 => {
            let _ = depth;
            Ok(rest)
        }
        65 => {
            let _ = depth;
            Ok(rest)
        }
        66 => {
            let _ = depth;
            Ok(rest)
        }
        67 => {
            let _ = depth;
            Ok(rest)
        }
        68 => {
            let _ = depth;
            Ok(rest)
        }
        69 => {
            let _ = depth;
            Ok(rest)
        }
        70 => {
            let _ = depth;
            Ok(rest)
        }
        71 => {
            let _ = depth;
            Ok(rest)
        }
        72 => {
            let _ = depth;
            Ok(rest)
        }
        73 => {
            let _ = depth;
            Ok(rest)
        }
        74 => {
            let _ = depth;
            Ok(rest)
        }
        75 => {
            let _ = depth;
            Ok(rest)
        }
        76 => {
            let _ = depth;
            Ok(rest)
        }
        77 => {
            let _ = depth;
            Ok(rest)
        }
        78 => {
            let _ = depth;
            Ok(rest)
        }
        79 => {
            let _ = depth;
            Ok(rest)
        }
        80 => {
            let _ = depth;
            Ok(rest)
        }
        81 => {
            let _ = depth;
            Ok(rest)
        }
        82 => {
            let _ = depth;
            Ok(rest)
        }
        83 => {
            let _ = depth;
            Ok(rest)
        }
        84 => {
            let _ = depth;
            Ok(rest)
        }
        85 => {
            let _ = depth;
            Ok(rest)
        }
        86 => {
            let _ = depth;
            Ok(rest)
        }
        87 => {
            let _ = depth;
            Ok(rest)
        }
        88 => {
            let _ = depth;
            Ok(rest)
        }
        89 => {
            let _ = depth;
            Ok(rest)
        }
        90 => {
            let _ = depth;
            Ok(rest)
        }
        91 => {
            let _ = depth;
            Ok(rest)
        }
        92 => {
            let _ = depth;
            Ok(rest)
        }
        93 => {
            let _ = depth;
            Ok(rest)
        }
        94 => {
            let _ = depth;
            Ok(rest)
        }
        95 => {
            let _ = depth;
            Ok(rest)
        }
        96 => {
            let _ = depth;
            Ok(rest)
        }
        97 => {
            let _ = depth;
            Ok(rest)
        }
        98 => {
            let _ = depth;
            Ok(rest)
        }
        99 => {
            let _ = depth;
            Ok(rest)
        }
        100 => {
            let _ = depth;
            Ok(rest)
        }
        101 => {
            let _ = depth;
            Ok(rest)
        }
        102 => {
            let _ = depth;
            Ok(rest)
        }
        103 => {
            let _ = depth;
            Ok(rest)
        }
        104 => {
            let _ = depth;
            Ok(rest)
        }
        105 => {
            let _ = depth;
            Ok(rest)
        }
        106 => {
            let _ = depth;
            Ok(rest)
        }
        107 => {
            let _ = depth;
            Ok(rest)
        }
        108 => {
            let _ = depth;
            Ok(rest)
        }
        109 => {
            let _ = depth;
            Ok(rest)
        }
        110 => {
            let _ = depth;
            Ok(rest)
        }
        111 => {
            let _ = depth;
            Ok(rest)
        }
        112 => {
            let _ = depth;
            Ok(rest)
        }
        113 => {
            let _ = depth;
            Ok(rest)
        }
        114 => {
            let _ = depth;
            Ok(rest)
        }
        115 => {
            let _ = depth;
            Ok(rest)
        }
        116 => {
            let _ = depth;
            Ok(rest)
        }
        117 => {
            let _ = depth;
            Ok(rest)
        }
        118 => {
            let _ = depth;
            Ok(rest)
        }
        119 => {
            let _ = depth;
            Ok(rest)
        }
        120 => {
            let _ = depth;
            Ok(rest)
        }
        121 => {
            let _ = depth;
            Ok(rest)
        }
        122 => {
            let _ = depth;
            Ok(rest)
        }
        123 => {
            let _ = depth;
            Ok(rest)
        }
        124 => {
            let _ = depth;
            Ok(rest)
        }
        125 => {
            let _ = depth;
            Ok(rest)
        }
        126 => {
            let _ = depth;
            Ok(rest)
        }
        127 => {
            let _ = depth;
            Ok(rest)
        }
        128 => {
            let _ = depth;
            Ok(rest)
        }
        129 => {
            let _ = depth;
            Ok(rest)
        }
        130 => {
            let _ = depth;
            Ok(rest)
        }
        131 => {
            let _ = depth;
            Ok(rest)
        }
        132 => {
            let _ = depth;
            Ok(rest)
        }
        133 => {
            let _ = depth;
            Ok(rest)
        }
        134 => {
            let _ = depth;
            Ok(rest)
        }
        135 => {
            let _ = depth;
            Ok(rest)
        }
        136 => {
            let _ = depth;
            Ok(rest)
        }
        137 => {
            let _ = depth;
            Ok(rest)
        }
        138 => {
            let _ = depth;
            Ok(rest)
        }
        139 => {
            let _ = depth;
            Ok(rest)
        }
        140 => {
            let _ = depth;
            Ok(rest)
        }
        141 => {
            let _ = depth;
            Ok(rest)
        }
        142 => {
            let _ = depth;
            Ok(rest)
        }
        143 => {
            let _ = depth;
            Ok(rest)
        }
        144 => {
            let _ = depth;
            Ok(rest)
        }
        145 => {
            let _ = depth;
            Ok(rest)
        }
        146 => {
            let _ = depth;
            Ok(rest)
        }
        147 => {
            let _ = depth;
            Ok(rest)
        }
        148 => {
            let _ = depth;
            Ok(rest)
        }
        149 => {
            let _ = depth;
            Ok(rest)
        }
        150 => {
            let _ = depth;
            Ok(rest)
        }
        151 => {
            let _ = depth;
            Ok(rest)
        }
        152 => {
            let _ = depth;
            Ok(rest)
        }
        153 => {
            let _ = depth;
            Ok(rest)
        }
        154 => {
            let _ = depth;
            Ok(rest)
        }
        155 => {
            let _ = depth;
            Ok(rest)
        }
        156 => {
            let _ = depth;
            Ok(rest)
        }
        157 => {
            let _ = depth;
            Ok(rest)
        }
        158 => {
            let _ = depth;
            Ok(rest)
        }
        159 => {
            let _ = depth;
            Ok(rest)
        }
        160 => {
            let _ = depth;
            Ok(rest)
        }
        161 => {
            let _ = depth;
            Ok(rest)
        }
        162 => {
            let _ = depth;
            Ok(rest)
        }
        163 => {
            let _ = depth;
            Ok(rest)
        }
        164 => {
            let _ = depth;
            Ok(rest)
        }
        165 => {
            let _ = depth;
            Ok(rest)
        }
        166 => {
            let _ = depth;
            Ok(rest)
        }
        167 => {
            let _ = depth;
            Ok(rest)
        }
        168 => {
            let _ = depth;
            Ok(rest)
        }
        169 => {
            let _ = depth;
            Ok(rest)
        }
        170 => {
            let _ = depth;
            Ok(rest)
        }
        171 => {
            let _ = depth;
            Ok(rest)
        }
        172 => {
            let _ = depth;
            Ok(rest)
        }
        173 => {
            let _ = depth;
            Ok(rest)
        }
        174 => {
            let _ = depth;
            Ok(rest)
        }
        175 => {
            let _ = depth;
            Ok(rest)
        }
        176 => {
            let _ = depth;
            Ok(rest)
        }
        177 => {
            let _ = depth;
            Ok(rest)
        }
        178 => {
            let _ = depth;
            Ok(rest)
        }
        179 => {
            let _ = depth;
            Ok(rest)
        }
        180 => {
            let _ = depth;
            Ok(rest)
        }
        181 => {
            let _ = depth;
            Ok(rest)
        }
        182 => {
            let _ = depth;
            Ok(rest)
        }
        183 => {
            let _ = depth;
            Ok(rest)
        }
        184 => {
            let _ = depth;
            Ok(rest)
        }
        185 => {
            let _ = depth;
            Ok(rest)
        }
        186 => {
            let _ = depth;
            Ok(rest)
        }
        187 => {
            let _ = depth;
            Ok(rest)
        }
        188 => {
            let _ = depth;
            Ok(rest)
        }
        189 => {
            let _ = depth;
            Ok(rest)
        }
        190 => {
            let _ = depth;
            Ok(rest)
        }
        191 => {
            let _ = depth;
            Ok(rest)
        }
        192 => {
            let _ = depth;
            Ok(rest)
        }
        193 => {
            let _ = depth;
            Ok(rest)
        }
        194 => {
            let _ = depth;
            Ok(rest)
        }
        195 => {
            let _ = depth;
            Ok(rest)
        }
        196 => {
            let _ = depth;
            Ok(rest)
        }
        197 => {
            let _ = depth;
            Ok(rest)
        }
        198 => {
            let _ = depth;
            Ok(rest)
        }
        199 => {
            let _ = depth;
            Ok(rest)
        }
        200 => {
            let _ = depth;
            Ok(rest)
        }
        201 => {
            let _ = depth;
            Ok(rest)
        }
        202 => {
            let _ = depth;
            Ok(rest)
        }
        203 => {
            let _ = depth;
            Ok(rest)
        }
        204 => {
            let _ = depth;
            Ok(rest)
        }
        205 => {
            let _ = depth;
            Ok(rest)
        }
        206 => {
            let _ = depth;
            Ok(rest)
        }
        207 => {
            let _ = depth;
            Ok(rest)
        }
        208 => {
            let _ = depth;
            Ok(rest)
        }
        209 => {
            let _ = depth;
            Ok(rest)
        }
        210 => {
            let _ = depth;
            Ok(rest)
        }
        211 => {
            let _ = depth;
            Ok(rest)
        }
        212 => {
            let _ = depth;
            Ok(rest)
        }
        213 => {
            let _ = depth;
            Ok(rest)
        }
        214 => {
            let _ = depth;
            Ok(rest)
        }
        215 => {
            let _ = depth;
            Ok(rest)
        }
        216 => {
            let _ = depth;
            Ok(rest)
        }
        217 => {
            let _ = depth;
            Ok(rest)
        }
        218 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_593(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_594(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_596(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_86(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_597(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_597(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_183(input, child)
}

pub fn skip_type_598(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_599(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_532(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_600(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_57(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_600(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_532(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_601(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_603(cur, child)?;
            cur = skip_type_4(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_604(cur, child)?;
            cur = skip_type_4(cur, child)?;
            cur = skip_type_57(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_602(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_603(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_602(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_604(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_603(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_606(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_607(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_608(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_613(input, child)
}

pub fn skip_type_609(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_610(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_610(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_90(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_611(rest, child)?;
    rest = skip_type_213(rest, child)?;
    rest = skip_type_205(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_611(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_612(cur, child)?;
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

pub fn skip_type_612(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_613(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_609(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_614(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_615(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_616(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_617(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_617(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_619(input, child)
}

pub fn skip_type_618(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_92(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_619(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_618(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_620(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_621(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_621(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_623(input, child)
}

pub fn skip_type_622(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_623(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_622(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_624(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_625(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_626(input, child)
}

pub fn skip_type_626(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_497(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_631(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_217(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_632(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_633(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_633(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_634(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_636(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_637(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_638(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_640(input, child)
}

pub fn skip_type_639(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_36(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_640(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_639(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_641(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_642(rest, child)?;
    rest = skip_type_202(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_642(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_99(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_643(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_99(rest, child)?;
    rest = skip_type_644(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_644(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_646(input, child)
}

pub fn skip_type_645(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_36(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_646(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_645(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_647(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_34(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_648(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        24 => {
            let _ = depth;
            Ok(rest)
        }
        25 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_650(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_651(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_370(rest, child)?;
    rest = skip_type_652(rest, child)?;
    rest = skip_type_657(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_652(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_653(rest, child)?;
    rest = skip_type_653(rest, child)?;
    rest = skip_type_654(rest, child)?;
    rest = skip_type_655(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_653(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_55(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_654(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_112(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_655(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_656(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_656(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let _ = child;
    Ok(support::take_chunk::<256>(input)?.1)
}

pub fn skip_type_657(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_658(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_658(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_658(cur, child)?;
            Ok(cur)
        }
        3 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_658(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_658(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_655(rest, child)?;
    rest = skip_type_654(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_659(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_660(rest, child)?;
    rest = skip_type_662(rest, child)?;
    rest = skip_type_663(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_660(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_655(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_661(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_661(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_662(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_370(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_663(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_660(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_664(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_657(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_665(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_652(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_666(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_667(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_14(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_669(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_670(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_671(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_81(rest, child)?;
    rest = skip_type_672(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_672(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_611(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_673(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        24 => {
            let _ = depth;
            Ok(rest)
        }
        25 => {
            let _ = depth;
            Ok(rest)
        }
        26 => {
            let _ = depth;
            Ok(rest)
        }
        27 => {
            let _ = depth;
            Ok(rest)
        }
        28 => {
            let _ = depth;
            Ok(rest)
        }
        29 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_674(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_675(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_675(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_676(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_677(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_678(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_15(input, child)
}

pub fn skip_type_679(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_415(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_680(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_612(rest, child)?;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_681(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_681(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_682(input, child)
}

pub fn skip_type_682(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_683(input, child)
}

pub fn skip_type_683(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_684(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_684(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_685(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_686(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_687(rest, child)?;
    rest = skip_type_688(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_687(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_688(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_689(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    Ok(input)
}

pub fn skip_type_696(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_43(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_697(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        24 => {
            let _ = depth;
            Ok(rest)
        }
        25 => {
            let _ = depth;
            Ok(rest)
        }
        26 => {
            let _ = depth;
            Ok(rest)
        }
        27 => {
            let _ = depth;
            Ok(rest)
        }
        28 => {
            let _ = depth;
            Ok(rest)
        }
        29 => {
            let _ = depth;
            Ok(rest)
        }
        30 => {
            let _ = depth;
            Ok(rest)
        }
        31 => {
            let _ = depth;
            Ok(rest)
        }
        32 => {
            let _ = depth;
            Ok(rest)
        }
        33 => {
            let _ = depth;
            Ok(rest)
        }
        34 => {
            let _ = depth;
            Ok(rest)
        }
        35 => {
            let _ = depth;
            Ok(rest)
        }
        36 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_698(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_419(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_699(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_700(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_701(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_202(rest, child)?;
    rest = skip_type_702(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_702(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_705(input, child)
}

pub fn skip_type_703(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_171(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_704(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_704(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_700(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_705(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_706(input, child)
}

pub fn skip_type_706(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_707(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_707(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_703(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_708(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_128(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_709(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        23 => {
            let _ = depth;
            Ok(rest)
        }
        24 => {
            let _ = depth;
            Ok(rest)
        }
        25 => {
            let _ = depth;
            Ok(rest)
        }
        26 => {
            let _ = depth;
            Ok(rest)
        }
        27 => {
            let _ = depth;
            Ok(rest)
        }
        28 => {
            let _ = depth;
            Ok(rest)
        }
        29 => {
            let _ = depth;
            Ok(rest)
        }
        30 => {
            let _ = depth;
            Ok(rest)
        }
        31 => {
            let _ = depth;
            Ok(rest)
        }
        32 => {
            let _ = depth;
            Ok(rest)
        }
        33 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_710(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_436(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_711(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_437(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_171(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_712(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_438(rest, child)?;
    rest = skip_type_439(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_713(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_81(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_714(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_715(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_131(rest, child)?;
    rest = skip_type_400(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_716(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_653(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_653(cur, child)?;
            Ok(cur)
        }
        2 => {
            let _ = depth;
            Ok(rest)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_717(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_718(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_719(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_139(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_202(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_719(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_720(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_720(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_721(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_722(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_723(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_723(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_724(rest, child)?;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_724(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_725(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_514(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_726(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_729(input, child)
}

pub fn skip_type_727(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_728(rest, child)?;
    rest = skip_type_42(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_728(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_729(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_727(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_730(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_720(rest, child)?;
    rest = skip_type_724(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_731(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_736(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    rest = skip_type_160(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_737(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_738(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_739(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_740(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_739(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_741(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_4(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_742(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_743(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_743(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_744(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_745(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_744(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            let mut cur = rest;
            cur = skip_type_2(cur, child)?;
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
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_745(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_2(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_746(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_747(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_747(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_748(input, child)
}

pub fn skip_type_748(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_749(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_749(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_160(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_750(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_746(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_751(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_49(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_108(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_753(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_108(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_755(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_756(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_743(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_756(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_148(rest, child)?;
    rest = skip_type_148(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_757(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_758(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_759(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_759(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_760(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_761(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_761(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_99(rest, child)?;
    rest = skip_type_148(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_762(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_763(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_763(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_764(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_764(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_765(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_765(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_19(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_766(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_767(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_49(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_768(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_766(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_769(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_25(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_770(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_771(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_771(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_772(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_772(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_773(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_776(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_777(cur, child)?;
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

pub fn skip_type_777(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_103(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_778(rest, child)?;
    rest = skip_type_779(rest, child)?;
    rest = skip_type_654(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_778(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_114(rest, child)?;
    rest = skip_type_114(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_779(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_780(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_780(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_202(rest, child)?;
    rest = skip_type_202(rest, child)?;
    rest = skip_type_202(rest, child)?;
    rest = skip_type_202(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_781(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_782(cur, child)?;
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

pub fn skip_type_782(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_103(rest, child)?;
    rest = skip_type_55(rest, child)?;
    rest = skip_type_778(rest, child)?;
    rest = skip_type_779(rest, child)?;
    rest = skip_type_654(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_783(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_659(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_784(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_664(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_785(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_665(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_786(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_783(rest, child)?;
    rest = skip_type_784(rest, child)?;
    rest = skip_type_785(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_787(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_116(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_788(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_783(rest, child)?;
    rest = skip_type_785(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_789(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_793(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_790(rest, child)?;
    rest = skip_type_794(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_790(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_791(cur, child)?;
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

pub fn skip_type_791(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_792(rest, child)?;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_792(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_793(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_6(cur, child)?;
            Ok(cur)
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

pub fn skip_type_794(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_795(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_795(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_21(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_797(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_12(rest, child)?;
    rest = skip_type_793(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_798(rest, child)?;
    rest = skip_type_794(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_798(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_799(cur, child)?;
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

pub fn skip_type_799(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_791(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_800(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_801(cur, child)?;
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

pub fn skip_type_801(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_14(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_802(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_516(cur, child)?;
            Ok(cur)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_803(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_803(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_804(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_805(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_805(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_807(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_53(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_806(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u16, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_807(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_808(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_808(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_809(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_809(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_810(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_810(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_13(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_811(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_805(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_812(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_813(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_813(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_805(rest, child)?;
    rest = skip_type_814(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_814(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_815(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_815(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u64, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_816(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_817(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_817(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_540(rest, child)?;
    rest = skip_type_543(rest, child)?;
    rest = skip_type_818(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_188(rest, child)?;
    rest = skip_type_188(rest, child)?;
    rest = skip_type_190(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_818(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_819(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_819(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_815(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_820(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_817(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_821(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_822(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_822(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_540(rest, child)?;
    rest = skip_type_543(rest, child)?;
    rest = skip_type_818(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_806(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_823(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_822(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_824(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_825(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_825(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_826(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_0(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_826(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_827(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_827(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    for _ in 0..2usize {
        rest = skip_type_43(rest, child)?;
    }
    Ok(rest)
}

pub fn skip_type_828(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_824(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_829(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_830(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_830(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_826(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_70(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_831(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_829(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_832(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_833(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_833(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_834(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_835(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_835(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_836(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_836(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_412(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_837(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_838(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_838(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_839(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_839(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_840(rest, child)?;
    rest = skip_type_840(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_842(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_70(rest, child)?;
    rest = skip_type_355(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_840(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_841(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_841(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u8, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_842(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;
    let (_, rest): (u128, &[u8]) =
        bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    Ok(rest)
}

pub fn skip_type_843(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_844(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_844(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_845(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_845(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_840(rest, child)?;
    rest = skip_type_840(rest, child)?;
    rest = skip_type_70(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_842(rest, child)?;
    rest = skip_type_355(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_190(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_183(rest, child)?;
    rest = skip_type_183(rest, child)?;
    rest = skip_type_846(rest, child)?;
    rest = skip_type_848(rest, child)?;
    rest = skip_type_536(rest, child)?;
    rest = skip_type_536(rest, child)?;
    rest = skip_type_849(rest, child)?;
    rest = skip_type_191(rest, child)?;
    rest = skip_type_850(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_849(rest, child)?;
    rest = skip_type_191(rest, child)?;
    rest = skip_type_850(rest, child)?;
    rest = skip_type_852(rest, child)?;
    rest = skip_type_852(rest, child)?;
    rest = skip_type_853(rest, child)?;
    rest = skip_type_818(rest, child)?;
    rest = skip_type_850(rest, child)?;
    rest = skip_type_850(rest, child)?;
    rest = skip_type_850(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_846(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_847(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_847(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_545(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_848(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_540(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_849(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_190(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_850(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_815(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_851(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_806(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_852(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_182(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_853(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_854(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_854(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_182(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_855(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_856(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_856(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_183(rest, child)?;
    rest = skip_type_183(rest, child)?;
    rest = skip_type_536(rest, child)?;
    rest = skip_type_536(rest, child)?;
    rest = skip_type_849(rest, child)?;
    rest = skip_type_191(rest, child)?;
    rest = skip_type_850(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_851(rest, child)?;
    rest = skip_type_849(rest, child)?;
    rest = skip_type_191(rest, child)?;
    rest = skip_type_850(rest, child)?;
    rest = skip_type_852(rest, child)?;
    rest = skip_type_852(rest, child)?;
    rest = skip_type_857(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_857(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_850(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_858(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_859(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_859(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_860(rest, child)?;
    rest = skip_type_860(rest, child)?;
    rest = skip_type_861(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_81(rest, child)?;
    rest = skip_type_81(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_864(rest, child)?;
    rest = skip_type_864(rest, child)?;
    rest = skip_type_414(rest, child)?;
    rest = skip_type_864(rest, child)?;
    rest = skip_type_864(rest, child)?;
    rest = skip_type_414(rest, child)?;
    rest = skip_type_864(rest, child)?;
    rest = skip_type_414(rest, child)?;
    rest = skip_type_865(rest, child)?;
    rest = skip_type_866(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_414(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_867(rest, child)?;
    rest = skip_type_867(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_414(rest, child)?;
    rest = skip_type_414(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_867(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_867(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_863(rest, child)?;
    rest = skip_type_862(rest, child)?;
    rest = skip_type_868(rest, child)?;
    rest = skip_type_868(rest, child)?;
    rest = skip_type_869(rest, child)?;
    rest = skip_type_870(rest, child)?;
    rest = skip_type_871(rest, child)?;
    rest = skip_type_871(rest, child)?;
    rest = skip_type_872(rest, child)?;
    rest = skip_type_873(rest, child)?;
    rest = skip_type_874(rest, child)?;
    rest = skip_type_875(rest, child)?;
    rest = skip_type_875(rest, child)?;
    rest = skip_type_875(rest, child)?;
    rest = skip_type_875(rest, child)?;
    rest = skip_type_872(rest, child)?;
    rest = skip_type_873(rest, child)?;
    rest = skip_type_874(rest, child)?;
    rest = skip_type_876(rest, child)?;
    rest = skip_type_876(rest, child)?;
    rest = skip_type_877(rest, child)?;
    rest = skip_type_878(rest, child)?;
    rest = skip_type_872(rest, child)?;
    rest = skip_type_879(rest, child)?;
    rest = skip_type_874(rest, child)?;
    rest = skip_type_874(rest, child)?;
    rest = skip_type_874(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_860(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_840(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_861(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_862(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_13(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_863(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_190(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_864(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_815(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_865(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_842(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_866(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_355(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_867(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_10(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_868(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_183(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_869(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_846(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_870(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_848(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_871(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_536(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_872(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_849(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_873(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_191(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_874(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_850(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_875(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_851(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_876(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_852(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_877(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_853(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_878(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_818(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_879(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_880(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_880(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_881(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_881(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_840(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_882(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_883(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_883(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_884(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_884(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_885(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_885(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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
            cur = skip_type_190(cur, child)?;
            Ok(cur)
        }
        2 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_143(cur, child)?;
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
            cur = skip_type_842(cur, child)?;
            Ok(cur)
        }
        5 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_182(cur, child)?;
            Ok(cur)
        }
        6 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_836(cur, child)?;
            Ok(cur)
        }
        7 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_59(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_886(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_887(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_887(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_191(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_888(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_889(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_889(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_191(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_809(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_890(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_202(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_356(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_356(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_891(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_892(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_892(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_356(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_356(rest, child)?;
    rest = skip_type_43(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_893(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_894(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_894(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_895(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_894(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_896(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_202(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_43(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_9(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_897(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_898(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_898(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_54(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_182(rest, child)?;
    rest = skip_type_13(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_899(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_900(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_900(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_897(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_901(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_898(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_903(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_908(input, child)
}

pub fn skip_type_904(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    skip_type_906(input, child)
}

pub fn skip_type_905(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_815(rest, child)?;
    rest = skip_type_815(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_906(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_907(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_907(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_905(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_908(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_909(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_909(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_904(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_911(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_514(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_912(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_636(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_913(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_914(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_914(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_915(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_916(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_916(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_917(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_917(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_918(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_915(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_919(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_920(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_920(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_921(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_922(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_922(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_923(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_922(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_924(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_925(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_925(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_926(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_927(rest, child)?;
    rest = skip_type_81(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_927(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_925(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_928(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_929(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_929(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_930(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_929(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_931(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_932(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_933(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_933(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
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

pub fn skip_type_934(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_933(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_935(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_936(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_936(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_937(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_938(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_938(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_583(rest, child)?;
    rest = skip_type_76(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_939(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_938(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_940(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_941(cur, child)?;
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

pub fn skip_type_941(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_76(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_942(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_943(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_943(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_76(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_944(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_945(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_945(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_946(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_947(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_947(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_948(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_948(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_949(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_949(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_950(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_950(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_2(rest, child)?;
    rest = skip_type_951(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_951(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_952(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_952(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_953(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_556(rest, child)?;
    rest = skip_type_954(rest, child)?;
    rest = skip_type_1(rest, child)?;
    rest = skip_type_957(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_954(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_955(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_955(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_956(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_956(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_1(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_957(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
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

pub fn skip_type_958(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_99(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_954(rest, child)?;
    rest = skip_type_1(rest, child)?;
    rest = skip_type_959(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_959(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_556(rest, child)?;
    rest = skip_type_957(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_960(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_961(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_961(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_15(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_963(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_136(rest, child)?;
    rest = skip_type_137(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_964(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_965(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_965(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_966(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_967(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_967(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_59(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_968(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_969(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_969(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_718(rest, child)?;
    rest = skip_type_0(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_970(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_969(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_971(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_972(cur, child)?;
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

pub fn skip_type_972(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_973(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_974(cur, child)?;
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

pub fn skip_type_974(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_975(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_10(rest, child)?;
    rest = skip_type_138(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_976(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_977(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_977(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_722(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    rest = skip_type_4(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_978(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_977(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_979(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_980(cur, child)?;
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

pub fn skip_type_980(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_981(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_982(cur, child)?;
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

pub fn skip_type_982(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_983(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_984(cur, child)?;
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

pub fn skip_type_984(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_985(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_986(cur, child)?;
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

pub fn skip_type_986(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_987(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (len, mut rest) =
        bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
        for _ in 0..len {
            rest = skip_type_988(rest, child)?;
        }
    }
    Ok(rest)
}

pub fn skip_type_988(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_42(rest, child)?;
    rest = skip_type_7(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_989(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_44(rest, child)?;
    rest = skip_type_6(rest, child)?;
    rest = skip_type_44(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_990(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_991(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}

pub fn skip_type_991(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    let mut rest = input;
    rest = skip_type_234(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_15(rest, child)?;
    rest = skip_type_241(rest, child)?;
    let _ = child;
    Ok(rest)
}

pub fn skip_type_992(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let ([tag], rest) = support::take_chunk::<1>(input)?;
    match tag {
        0 => {
            let _ = depth;
            Ok(rest)
        }
        1 => {
            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            let mut cur = rest;
            cur = skip_type_448(cur, child)?;
            Ok(cur)
        }
        _ => Err(DecodeError::Malformed),
    }
}
