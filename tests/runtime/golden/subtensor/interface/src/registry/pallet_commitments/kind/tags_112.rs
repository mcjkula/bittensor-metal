//! The readers for tags 112 through 127.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_14::{
    Raw111, Raw112, Raw113, Raw114, Raw115, Raw116, Raw117, Raw118,
};
use crate::registry::pallet_commitments::kind::payloads_15::{
    Raw119, Raw120, Raw121, Raw122, Raw123, Raw124, Raw125, Raw126,
};

/// Reads the payload of a tag from 112 through 127.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        112 => read_112(rest),
        113 => read_113(rest),
        114 => read_114(rest),
        115 => read_115(rest),
        116 => read_116(rest),
        117 => read_117(rest),
        118 => read_118(rest),
        119 => read_119(rest),
        120 => read_120(rest),
        121 => read_121(rest),
        122 => read_122(rest),
        123 => read_123(rest),
        124 => read_124(rest),
        125 => read_125(rest),
        126 => read_126(rest),
        127 => read_127(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw111`.
fn read_112(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 111])?;
    Ok((Kind::Raw111(Raw111 { value }), rest))
}

/// Reads the fields of `Raw112`.
fn read_113(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 112])?;
    Ok((Kind::Raw112(Raw112 { value }), rest))
}

/// Reads the fields of `Raw113`.
fn read_114(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 113])?;
    Ok((Kind::Raw113(Raw113 { value }), rest))
}

/// Reads the fields of `Raw114`.
fn read_115(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 114])?;
    Ok((Kind::Raw114(Raw114 { value }), rest))
}

/// Reads the fields of `Raw115`.
fn read_116(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 115])?;
    Ok((Kind::Raw115(Raw115 { value }), rest))
}

/// Reads the fields of `Raw116`.
fn read_117(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 116])?;
    Ok((Kind::Raw116(Raw116 { value }), rest))
}

/// Reads the fields of `Raw117`.
fn read_118(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 117])?;
    Ok((Kind::Raw117(Raw117 { value }), rest))
}

/// Reads the fields of `Raw118`.
fn read_119(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 118])?;
    Ok((Kind::Raw118(Raw118 { value }), rest))
}

/// Reads the fields of `Raw119`.
fn read_120(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 119])?;
    Ok((Kind::Raw119(Raw119 { value }), rest))
}

/// Reads the fields of `Raw120`.
fn read_121(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 120])?;
    Ok((Kind::Raw120(Raw120 { value }), rest))
}

/// Reads the fields of `Raw121`.
fn read_122(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 121])?;
    Ok((Kind::Raw121(Raw121 { value }), rest))
}

/// Reads the fields of `Raw122`.
fn read_123(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 122])?;
    Ok((Kind::Raw122(Raw122 { value }), rest))
}

/// Reads the fields of `Raw123`.
fn read_124(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 123])?;
    Ok((Kind::Raw123(Raw123 { value }), rest))
}

/// Reads the fields of `Raw124`.
fn read_125(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 124])?;
    Ok((Kind::Raw124(Raw124 { value }), rest))
}

/// Reads the fields of `Raw125`.
fn read_126(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 125])?;
    Ok((Kind::Raw125(Raw125 { value }), rest))
}

/// Reads the fields of `Raw126`.
fn read_127(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 126])?;
    Ok((Kind::Raw126(Raw126 { value }), rest))
}
