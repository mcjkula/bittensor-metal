//! The type `subtensor_hashed.Descriptor`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_hashed::scheme::Scheme;

/// The decoded fields of `subtensor_hashed.Descriptor`.
#[derive(Debug, Clone, Copy)]
pub struct DescriptorView {
    /// The `version` field of this event.
    pub version: u8,
    /// The `scheme` field of this event.
    pub scheme: Scheme,
    /// The `initial_commitment` field of this event.
    pub initial_commitment: [u8; 32],
}

impl DescriptorView {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (version, rest) = fixed::scalar::<u8>(rest)?;
        let (scheme, rest) = Scheme::read(rest)?;
        let (initial_commitment, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
        Ok((Self { version, scheme, initial_commitment }, rest))
    }
}
