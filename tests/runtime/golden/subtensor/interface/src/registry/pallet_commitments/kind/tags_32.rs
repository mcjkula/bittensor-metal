//! The readers for tags 32 through 47.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_4::{
    Raw31, Raw32, Raw33, Raw34, Raw35, Raw36, Raw37, Raw38,
};
use crate::registry::pallet_commitments::kind::payloads_5::{
    Raw39, Raw40, Raw41, Raw42, Raw43, Raw44, Raw45, Raw46,
};

/// Reads the payload of a tag from 32 through 47.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        32 => read_32(rest),
        33 => read_33(rest),
        34 => read_34(rest),
        35 => read_35(rest),
        36 => read_36(rest),
        37 => read_37(rest),
        38 => read_38(rest),
        39 => read_39(rest),
        40 => read_40(rest),
        41 => read_41(rest),
        42 => read_42(rest),
        43 => read_43(rest),
        44 => read_44(rest),
        45 => read_45(rest),
        46 => read_46(rest),
        47 => read_47(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw31`.
fn read_32(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 31])?;
    Ok((Kind::Raw31(Raw31 { value }), rest))
}

/// Reads the fields of `Raw32`.
fn read_33(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    Ok((Kind::Raw32(Raw32 { value }), rest))
}

/// Reads the fields of `Raw33`.
fn read_34(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 33])?;
    Ok((Kind::Raw33(Raw33 { value }), rest))
}

/// Reads the fields of `Raw34`.
fn read_35(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 34])?;
    Ok((Kind::Raw34(Raw34 { value }), rest))
}

/// Reads the fields of `Raw35`.
fn read_36(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 35])?;
    Ok((Kind::Raw35(Raw35 { value }), rest))
}

/// Reads the fields of `Raw36`.
fn read_37(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 36])?;
    Ok((Kind::Raw36(Raw36 { value }), rest))
}

/// Reads the fields of `Raw37`.
fn read_38(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 37])?;
    Ok((Kind::Raw37(Raw37 { value }), rest))
}

/// Reads the fields of `Raw38`.
fn read_39(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 38])?;
    Ok((Kind::Raw38(Raw38 { value }), rest))
}

/// Reads the fields of `Raw39`.
fn read_40(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 39])?;
    Ok((Kind::Raw39(Raw39 { value }), rest))
}

/// Reads the fields of `Raw40`.
fn read_41(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 40])?;
    Ok((Kind::Raw40(Raw40 { value }), rest))
}

/// Reads the fields of `Raw41`.
fn read_42(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 41])?;
    Ok((Kind::Raw41(Raw41 { value }), rest))
}

/// Reads the fields of `Raw42`.
fn read_43(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 42])?;
    Ok((Kind::Raw42(Raw42 { value }), rest))
}

/// Reads the fields of `Raw43`.
fn read_44(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 43])?;
    Ok((Kind::Raw43(Raw43 { value }), rest))
}

/// Reads the fields of `Raw44`.
fn read_45(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 44])?;
    Ok((Kind::Raw44(Raw44 { value }), rest))
}

/// Reads the fields of `Raw45`.
fn read_46(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 45])?;
    Ok((Kind::Raw45(Raw45 { value }), rest))
}

/// Reads the fields of `Raw46`.
fn read_47(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 46])?;
    Ok((Kind::Raw46(Raw46 { value }), rest))
}
