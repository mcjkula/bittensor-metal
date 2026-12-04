//! The runtime API method `BabeApi::submit_report_equivocation_unsigned_extrinsic`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_consensus_babe::opaque_key_ownership_proof::OpaqueKeyOwnershipProof;
use crate::registry::sp_consensus_slots::equivocation_proof::EquivocationProof;

/// The input of `BabeApi::submit_report_equivocation_unsigned_extrinsic`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `equivocation_proof`, of type `sp_consensus_slots::EquivocationProof`.
    pub equivocation_proof: EquivocationProof<'input>,
    /// The field `key_owner_proof`, of type `sp_consensus_babe::OpaqueKeyOwnershipProof`.
    pub key_owner_proof: OpaqueKeyOwnershipProof<'input>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.equivocation_proof.encoded_len(lent)?)?;
        size = input::add(size, self.key_owner_proof.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.equivocation_proof.write(rest)?;
        rest = self.key_owner_proof.write(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of
/// `BabeApi::submit_report_equivocation_unsigned_extrinsic`.
pub fn decode(input: &[u8]) -> Result<Option<()>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => Ok((Some(()), rest)),
            _ => Err(DecodeError::InvalidTag),
        }
    })
}
