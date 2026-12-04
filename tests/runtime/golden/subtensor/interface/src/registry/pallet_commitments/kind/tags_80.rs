//! The readers for tags 80 through 95.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_10::{
    Raw79, Raw80, Raw81, Raw82, Raw83, Raw84, Raw85, Raw86,
};
use crate::registry::pallet_commitments::kind::payloads_11::{
    Raw87, Raw88, Raw89, Raw90, Raw91, Raw92, Raw93, Raw94,
};

/// Reads the payload of a tag from 80 through 95.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        80 => read_80(rest),
        81 => read_81(rest),
        82 => read_82(rest),
        83 => read_83(rest),
        84 => read_84(rest),
        85 => read_85(rest),
        86 => read_86(rest),
        87 => read_87(rest),
        88 => read_88(rest),
        89 => read_89(rest),
        90 => read_90(rest),
        91 => read_91(rest),
        92 => read_92(rest),
        93 => read_93(rest),
        94 => read_94(rest),
        95 => read_95(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw79`.
fn read_80(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 79])?;
    Ok((Kind::Raw79(Raw79 { value }), rest))
}

/// Reads the fields of `Raw80`.
fn read_81(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 80])?;
    Ok((Kind::Raw80(Raw80 { value }), rest))
}

/// Reads the fields of `Raw81`.
fn read_82(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 81])?;
    Ok((Kind::Raw81(Raw81 { value }), rest))
}

/// Reads the fields of `Raw82`.
fn read_83(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 82])?;
    Ok((Kind::Raw82(Raw82 { value }), rest))
}

/// Reads the fields of `Raw83`.
fn read_84(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 83])?;
    Ok((Kind::Raw83(Raw83 { value }), rest))
}

/// Reads the fields of `Raw84`.
fn read_85(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 84])?;
    Ok((Kind::Raw84(Raw84 { value }), rest))
}

/// Reads the fields of `Raw85`.
fn read_86(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 85])?;
    Ok((Kind::Raw85(Raw85 { value }), rest))
}

/// Reads the fields of `Raw86`.
fn read_87(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 86])?;
    Ok((Kind::Raw86(Raw86 { value }), rest))
}

/// Reads the fields of `Raw87`.
fn read_88(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 87])?;
    Ok((Kind::Raw87(Raw87 { value }), rest))
}

/// Reads the fields of `Raw88`.
fn read_89(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 88])?;
    Ok((Kind::Raw88(Raw88 { value }), rest))
}

/// Reads the fields of `Raw89`.
fn read_90(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 89])?;
    Ok((Kind::Raw89(Raw89 { value }), rest))
}

/// Reads the fields of `Raw90`.
fn read_91(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 90])?;
    Ok((Kind::Raw90(Raw90 { value }), rest))
}

/// Reads the fields of `Raw91`.
fn read_92(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 91])?;
    Ok((Kind::Raw91(Raw91 { value }), rest))
}

/// Reads the fields of `Raw92`.
fn read_93(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 92])?;
    Ok((Kind::Raw92(Raw92 { value }), rest))
}

/// Reads the fields of `Raw93`.
fn read_94(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 93])?;
    Ok((Kind::Raw93(Raw93 { value }), rest))
}

/// Reads the fields of `Raw94`.
fn read_95(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 94])?;
    Ok((Kind::Raw94(Raw94 { value }), rest))
}
