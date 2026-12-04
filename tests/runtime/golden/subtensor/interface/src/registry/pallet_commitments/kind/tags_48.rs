//! The readers for tags 48 through 63.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_6::{
    Raw47, Raw48, Raw49, Raw50, Raw51, Raw52, Raw53, Raw54,
};
use crate::registry::pallet_commitments::kind::payloads_7::{
    Raw55, Raw56, Raw57, Raw58, Raw59, Raw60, Raw61, Raw62,
};

/// Reads the payload of a tag from 48 through 63.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        48 => read_48(rest),
        49 => read_49(rest),
        50 => read_50(rest),
        51 => read_51(rest),
        52 => read_52(rest),
        53 => read_53(rest),
        54 => read_54(rest),
        55 => read_55(rest),
        56 => read_56(rest),
        57 => read_57(rest),
        58 => read_58(rest),
        59 => read_59(rest),
        60 => read_60(rest),
        61 => read_61(rest),
        62 => read_62(rest),
        63 => read_63(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw47`.
fn read_48(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 47])?;
    Ok((Kind::Raw47(Raw47 { value }), rest))
}

/// Reads the fields of `Raw48`.
fn read_49(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 48])?;
    Ok((Kind::Raw48(Raw48 { value }), rest))
}

/// Reads the fields of `Raw49`.
fn read_50(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 49])?;
    Ok((Kind::Raw49(Raw49 { value }), rest))
}

/// Reads the fields of `Raw50`.
fn read_51(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 50])?;
    Ok((Kind::Raw50(Raw50 { value }), rest))
}

/// Reads the fields of `Raw51`.
fn read_52(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 51])?;
    Ok((Kind::Raw51(Raw51 { value }), rest))
}

/// Reads the fields of `Raw52`.
fn read_53(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 52])?;
    Ok((Kind::Raw52(Raw52 { value }), rest))
}

/// Reads the fields of `Raw53`.
fn read_54(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 53])?;
    Ok((Kind::Raw53(Raw53 { value }), rest))
}

/// Reads the fields of `Raw54`.
fn read_55(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 54])?;
    Ok((Kind::Raw54(Raw54 { value }), rest))
}

/// Reads the fields of `Raw55`.
fn read_56(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 55])?;
    Ok((Kind::Raw55(Raw55 { value }), rest))
}

/// Reads the fields of `Raw56`.
fn read_57(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 56])?;
    Ok((Kind::Raw56(Raw56 { value }), rest))
}

/// Reads the fields of `Raw57`.
fn read_58(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 57])?;
    Ok((Kind::Raw57(Raw57 { value }), rest))
}

/// Reads the fields of `Raw58`.
fn read_59(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 58])?;
    Ok((Kind::Raw58(Raw58 { value }), rest))
}

/// Reads the fields of `Raw59`.
fn read_60(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 59])?;
    Ok((Kind::Raw59(Raw59 { value }), rest))
}

/// Reads the fields of `Raw60`.
fn read_61(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 60])?;
    Ok((Kind::Raw60(Raw60 { value }), rest))
}

/// Reads the fields of `Raw61`.
fn read_62(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 61])?;
    Ok((Kind::Raw61(Raw61 { value }), rest))
}

/// Reads the fields of `Raw62`.
fn read_63(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 62])?;
    Ok((Kind::Raw62(Raw62 { value }), rest))
}
