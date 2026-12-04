//! The readers for tags 64 through 79.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_8::{
    Raw63, Raw64, Raw65, Raw66, Raw67, Raw68, Raw69, Raw70,
};
use crate::registry::pallet_commitments::kind::payloads_9::{
    Raw71, Raw72, Raw73, Raw74, Raw75, Raw76, Raw77, Raw78,
};

/// Reads the payload of a tag from 64 through 79.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        64 => read_64(rest),
        65 => read_65(rest),
        66 => read_66(rest),
        67 => read_67(rest),
        68 => read_68(rest),
        69 => read_69(rest),
        70 => read_70(rest),
        71 => read_71(rest),
        72 => read_72(rest),
        73 => read_73(rest),
        74 => read_74(rest),
        75 => read_75(rest),
        76 => read_76(rest),
        77 => read_77(rest),
        78 => read_78(rest),
        79 => read_79(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw63`.
fn read_64(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 63])?;
    Ok((Kind::Raw63(Raw63 { value }), rest))
}

/// Reads the fields of `Raw64`.
fn read_65(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 64])?;
    Ok((Kind::Raw64(Raw64 { value }), rest))
}

/// Reads the fields of `Raw65`.
fn read_66(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 65])?;
    Ok((Kind::Raw65(Raw65 { value }), rest))
}

/// Reads the fields of `Raw66`.
fn read_67(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 66])?;
    Ok((Kind::Raw66(Raw66 { value }), rest))
}

/// Reads the fields of `Raw67`.
fn read_68(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 67])?;
    Ok((Kind::Raw67(Raw67 { value }), rest))
}

/// Reads the fields of `Raw68`.
fn read_69(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 68])?;
    Ok((Kind::Raw68(Raw68 { value }), rest))
}

/// Reads the fields of `Raw69`.
fn read_70(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 69])?;
    Ok((Kind::Raw69(Raw69 { value }), rest))
}

/// Reads the fields of `Raw70`.
fn read_71(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 70])?;
    Ok((Kind::Raw70(Raw70 { value }), rest))
}

/// Reads the fields of `Raw71`.
fn read_72(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 71])?;
    Ok((Kind::Raw71(Raw71 { value }), rest))
}

/// Reads the fields of `Raw72`.
fn read_73(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 72])?;
    Ok((Kind::Raw72(Raw72 { value }), rest))
}

/// Reads the fields of `Raw73`.
fn read_74(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 73])?;
    Ok((Kind::Raw73(Raw73 { value }), rest))
}

/// Reads the fields of `Raw74`.
fn read_75(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 74])?;
    Ok((Kind::Raw74(Raw74 { value }), rest))
}

/// Reads the fields of `Raw75`.
fn read_76(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 75])?;
    Ok((Kind::Raw75(Raw75 { value }), rest))
}

/// Reads the fields of `Raw76`.
fn read_77(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 76])?;
    Ok((Kind::Raw76(Raw76 { value }), rest))
}

/// Reads the fields of `Raw77`.
fn read_78(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 77])?;
    Ok((Kind::Raw77(Raw77 { value }), rest))
}

/// Reads the fields of `Raw78`.
fn read_79(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 78])?;
    Ok((Kind::Raw78(Raw78 { value }), rest))
}
