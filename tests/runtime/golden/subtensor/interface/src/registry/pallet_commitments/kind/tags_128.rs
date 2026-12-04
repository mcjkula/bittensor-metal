//! The readers for tags 128 through 143.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::Kind;
use crate::registry::pallet_commitments::kind::payloads_16::{
    BlakeTwo256, Keccak256, Raw127, Raw128, Sha256, ShaThree256, TimelockEncrypted,
};
use crate::registry::pallet_commitments::kind::payloads_17::{BigRaw, TimelockRevealFailed};
use crate::sequence::system_extrinsic_data::Cursor;

/// Reads the payload of a tag from 128 through 143.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    match tag {
        128 => read_128(rest),
        129 => read_129(rest),
        130 => read_130(rest),
        131 => read_131(rest),
        132 => read_132(rest),
        133 => read_133(rest),
        134 => read_134(rest),
        135 => Ok((Kind::ResetBondsFlag, rest)),
        136 => read_136(rest),
        137 => read_137(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Raw127`.
fn read_128(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 127])?;
    Ok((Kind::Raw127(Raw127 { value }), rest))
}

/// Reads the fields of `Raw128`.
fn read_129(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 128])?;
    Ok((Kind::Raw128(Raw128 { value }), rest))
}

/// Reads the fields of `BlakeTwo256`.
fn read_130(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    Ok((Kind::BlakeTwo256(BlakeTwo256 { value }), rest))
}

/// Reads the fields of `Sha256`.
fn read_131(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    Ok((Kind::Sha256(Sha256 { value }), rest))
}

/// Reads the fields of `Keccak256`.
fn read_132(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    Ok((Kind::Keccak256(Keccak256 { value }), rest))
}

/// Reads the fields of `ShaThree256`.
fn read_133(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    Ok((Kind::ShaThree256(ShaThree256 { value }), rest))
}

/// Reads the fields of `TimelockEncrypted`.
fn read_134(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (encrypted, rest) = Cursor::read_event(rest)?;
    let (reveal_round, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Kind::TimelockEncrypted(TimelockEncrypted { encrypted, reveal_round }), rest))
}

/// Reads the fields of `BigRaw`.
fn read_136(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (value, rest) = Cursor::read_event(rest)?;
    Ok((Kind::BigRaw(BigRaw { value }), rest))
}

/// Reads the fields of `TimelockRevealFailed`.
fn read_137(rest: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (encrypted, rest) = Cursor::read_event(rest)?;
    let (reveal_round, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Kind::TimelockRevealFailed(TimelockRevealFailed { encrypted, reveal_round }), rest))
}
