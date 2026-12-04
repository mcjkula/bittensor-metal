//! The readers for tags 96 through 111.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_12::{
    Raw95, Raw96, Raw97, Raw98, Raw99, Raw100, Raw101, Raw102,
};
use crate::registry::pallet_commitments::kind::payloads_13::{
    Raw103, Raw104, Raw105, Raw106, Raw107, Raw108, Raw109, Raw110,
};

/// Reads the payload of a tag from 96 through 111.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        96 => read_96(rest),
        97 => read_97(rest),
        98 => read_98(rest),
        99 => read_99(rest),
        100 => read_100(rest),
        101 => read_101(rest),
        102 => read_102(rest),
        103 => read_103(rest),
        104 => read_104(rest),
        105 => read_105(rest),
        106 => read_106(rest),
        107 => read_107(rest),
        108 => read_108(rest),
        109 => read_109(rest),
        110 => read_110(rest),
        111 => read_111(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw95`.
fn read_96(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 95])?;
    Ok((Kind::Raw95(Raw95 { value }), rest))
}

/// Reads the fields of `Raw96`.
fn read_97(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 96])?;
    Ok((Kind::Raw96(Raw96 { value }), rest))
}

/// Reads the fields of `Raw97`.
fn read_98(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 97])?;
    Ok((Kind::Raw97(Raw97 { value }), rest))
}

/// Reads the fields of `Raw98`.
fn read_99(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 98])?;
    Ok((Kind::Raw98(Raw98 { value }), rest))
}

/// Reads the fields of `Raw99`.
fn read_100(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 99])?;
    Ok((Kind::Raw99(Raw99 { value }), rest))
}

/// Reads the fields of `Raw100`.
fn read_101(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 100])?;
    Ok((Kind::Raw100(Raw100 { value }), rest))
}

/// Reads the fields of `Raw101`.
fn read_102(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 101])?;
    Ok((Kind::Raw101(Raw101 { value }), rest))
}

/// Reads the fields of `Raw102`.
fn read_103(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 102])?;
    Ok((Kind::Raw102(Raw102 { value }), rest))
}

/// Reads the fields of `Raw103`.
fn read_104(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 103])?;
    Ok((Kind::Raw103(Raw103 { value }), rest))
}

/// Reads the fields of `Raw104`.
fn read_105(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 104])?;
    Ok((Kind::Raw104(Raw104 { value }), rest))
}

/// Reads the fields of `Raw105`.
fn read_106(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 105])?;
    Ok((Kind::Raw105(Raw105 { value }), rest))
}

/// Reads the fields of `Raw106`.
fn read_107(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 106])?;
    Ok((Kind::Raw106(Raw106 { value }), rest))
}

/// Reads the fields of `Raw107`.
fn read_108(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 107])?;
    Ok((Kind::Raw107(Raw107 { value }), rest))
}

/// Reads the fields of `Raw108`.
fn read_109(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 108])?;
    Ok((Kind::Raw108(Raw108 { value }), rest))
}

/// Reads the fields of `Raw109`.
fn read_110(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 109])?;
    Ok((Kind::Raw109(Raw109 { value }), rest))
}

/// Reads the fields of `Raw110`.
fn read_111(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 110])?;
    Ok((Kind::Raw110(Raw110 { value }), rest))
}
