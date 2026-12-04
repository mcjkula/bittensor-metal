//! The readers for tags 16 through 31.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_2::{
    Raw15, Raw16, Raw17, Raw18, Raw19, Raw20, Raw21, Raw22,
};
use crate::registry::pallet_commitments::kind::payloads_3::{
    Raw23, Raw24, Raw25, Raw26, Raw27, Raw28, Raw29, Raw30,
};

/// Reads the payload of a tag from 16 through 31.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        16 => read_16(rest),
        17 => read_17(rest),
        18 => read_18(rest),
        19 => read_19(rest),
        20 => read_20(rest),
        21 => read_21(rest),
        22 => read_22(rest),
        23 => read_23(rest),
        24 => read_24(rest),
        25 => read_25(rest),
        26 => read_26(rest),
        27 => read_27(rest),
        28 => read_28(rest),
        29 => read_29(rest),
        30 => read_30(rest),
        31 => read_31(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw15`.
fn read_16(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 15])?;
    Ok((Kind::Raw15(Raw15 { value }), rest))
}

/// Reads the fields of `Raw16`.
fn read_17(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
    Ok((Kind::Raw16(Raw16 { value }), rest))
}

/// Reads the fields of `Raw17`.
fn read_18(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 17])?;
    Ok((Kind::Raw17(Raw17 { value }), rest))
}

/// Reads the fields of `Raw18`.
fn read_19(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 18])?;
    Ok((Kind::Raw18(Raw18 { value }), rest))
}

/// Reads the fields of `Raw19`.
fn read_20(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 19])?;
    Ok((Kind::Raw19(Raw19 { value }), rest))
}

/// Reads the fields of `Raw20`.
fn read_21(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 20])?;
    Ok((Kind::Raw20(Raw20 { value }), rest))
}

/// Reads the fields of `Raw21`.
fn read_22(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 21])?;
    Ok((Kind::Raw21(Raw21 { value }), rest))
}

/// Reads the fields of `Raw22`.
fn read_23(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 22])?;
    Ok((Kind::Raw22(Raw22 { value }), rest))
}

/// Reads the fields of `Raw23`.
fn read_24(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 23])?;
    Ok((Kind::Raw23(Raw23 { value }), rest))
}

/// Reads the fields of `Raw24`.
fn read_25(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 24])?;
    Ok((Kind::Raw24(Raw24 { value }), rest))
}

/// Reads the fields of `Raw25`.
fn read_26(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 25])?;
    Ok((Kind::Raw25(Raw25 { value }), rest))
}

/// Reads the fields of `Raw26`.
fn read_27(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 26])?;
    Ok((Kind::Raw26(Raw26 { value }), rest))
}

/// Reads the fields of `Raw27`.
fn read_28(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 27])?;
    Ok((Kind::Raw27(Raw27 { value }), rest))
}

/// Reads the fields of `Raw28`.
fn read_29(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 28])?;
    Ok((Kind::Raw28(Raw28 { value }), rest))
}

/// Reads the fields of `Raw29`.
fn read_30(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 29])?;
    Ok((Kind::Raw29(Raw29 { value }), rest))
}

/// Reads the fields of `Raw30`.
fn read_31(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 30])?;
    Ok((Kind::Raw30(Raw30 { value }), rest))
}
