//! The groups G1 over Fp and G2 over Fp2 of BLS12-381, with the compressed
//! point encodings of zkcrypto and arkworks.

use core::error::Error;
use core::fmt;

use crate::bls12_381::field::{self, SqrtError};

pub mod g1;
pub mod g2;

/// The flag of the first byte of an encoding that marks it compressed.
const COMPRESSION_FLAG: u8 = 0x80;

/// The flag of the first byte of an encoding that marks the point at infinity.
const INFINITY_FLAG: u8 = 0x40;

/// The bit of the sort flag in the first byte of an encoding.
const SORT_BIT: u32 = 5;

/// The flag of the first byte of an encoding that selects the larger y, in arkworks' order.
const SORT_FLAG: u8 = 1 << SORT_BIT;

/// The bits of the first byte of an encoding that belong to the coordinate.
const COORDINATE_MASK: u8 = !(COMPRESSION_FLAG | INFINITY_FLAG | SORT_FLAG);

/// Why a compressed point does not decode to a point of the subgroup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The infinity flag is set with the sort flag or a nonzero payload.
    InvalidInfinity,
    /// The input is not one compressed point long.
    InvalidLength,
    /// The compression flag is clear.
    MissingCompression,
    /// The coordinate x is on no point of the curve.
    NoSquareRoot,
    /// A coordinate is not below the field modulus.
    NonCanonical,
    /// The point is not in the prime-order subgroup.
    NotInSubgroup,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidInfinity => {
                "compressed BLS12-381 point sets infinity flag with sort flag or nonzero payload"
            }
            Self::InvalidLength => "compressed BLS12-381 point encoding has invalid length",
            Self::MissingCompression => "BLS12-381 point encoding does not set compression flag",
            Self::NoSquareRoot => "compressed BLS12-381 point x coordinate is not on the curve",
            Self::NonCanonical => {
                "compressed BLS12-381 point coordinate is not below the field modulus"
            }
            Self::NotInSubgroup => "decoded BLS12-381 point is not in the prime-order subgroup",
        })
    }
}

impl Error for DecodeError {}

/// Maps the error of a coordinate that has the right length.
const fn coordinate_error(error: field::DecodeError) -> DecodeError {
    match error {
        field::DecodeError::InvalidLength => DecodeError::InvalidLength,
        field::DecodeError::NonCanonical => DecodeError::NonCanonical,
    }
}

/// Maps the error of a square root of the curve equation.
const fn sqrt_error(error: SqrtError) -> DecodeError {
    match error {
        SqrtError::NoSquareRoot => DecodeError::NoSquareRoot,
    }
}

/// Returns whether every byte is zero.
fn payload_zero(bytes: &[u8]) -> bool {
    let mut accumulator: u8 = 0;
    for byte in bytes {
        accumulator |= byte;
    }
    accumulator == 0
}
