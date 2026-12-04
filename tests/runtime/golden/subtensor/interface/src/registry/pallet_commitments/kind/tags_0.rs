//! The readers for tags 0 through 15.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_0::{Raw1, Raw2, Raw3, Raw4, Raw5, Raw6};
use crate::registry::pallet_commitments::kind::payloads_1::{
    Raw7, Raw8, Raw9, Raw10, Raw11, Raw12, Raw13, Raw14,
};

/// Reads the payload of a tag from 0 through 15.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        0 => Ok((Kind::None, rest)),
        1 => Ok((Kind::Raw0, rest)),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        9 => read_9(rest),
        10 => read_10(rest),
        11 => read_11(rest),
        12 => read_12(rest),
        13 => read_13(rest),
        14 => read_14(rest),
        15 => read_15(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw1`.
fn read_2(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u8>(rest)?;
    Ok((Kind::Raw1(Raw1 { value }), rest))
}

/// Reads the fields of `Raw2`.
fn read_3(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 2])?;
    Ok((Kind::Raw2(Raw2 { value }), rest))
}

/// Reads the fields of `Raw3`.
fn read_4(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 3])?;
    Ok((Kind::Raw3(Raw3 { value }), rest))
}

/// Reads the fields of `Raw4`.
fn read_5(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 4])?;
    Ok((Kind::Raw4(Raw4 { value }), rest))
}

/// Reads the fields of `Raw5`.
fn read_6(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 5])?;
    Ok((Kind::Raw5(Raw5 { value }), rest))
}

/// Reads the fields of `Raw6`.
fn read_7(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 6])?;
    Ok((Kind::Raw6(Raw6 { value }), rest))
}

/// Reads the fields of `Raw7`.
fn read_8(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 7])?;
    Ok((Kind::Raw7(Raw7 { value }), rest))
}

/// Reads the fields of `Raw8`.
fn read_9(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 8])?;
    Ok((Kind::Raw8(Raw8 { value }), rest))
}

/// Reads the fields of `Raw9`.
fn read_10(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 9])?;
    Ok((Kind::Raw9(Raw9 { value }), rest))
}

/// Reads the fields of `Raw10`.
fn read_11(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 10])?;
    Ok((Kind::Raw10(Raw10 { value }), rest))
}

/// Reads the fields of `Raw11`.
fn read_12(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 11])?;
    Ok((Kind::Raw11(Raw11 { value }), rest))
}

/// Reads the fields of `Raw12`.
fn read_13(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 12])?;
    Ok((Kind::Raw12(Raw12 { value }), rest))
}

/// Reads the fields of `Raw13`.
fn read_14(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 13])?;
    Ok((Kind::Raw13(Raw13 { value }), rest))
}

/// Reads the fields of `Raw14`.
fn read_15(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 14])?;
    Ok((Kind::Raw14(Raw14 { value }), rest))
}
