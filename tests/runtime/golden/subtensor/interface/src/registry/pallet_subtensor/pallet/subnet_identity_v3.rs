//! The type `pallet_subtensor.pallet.SubnetIdentityV3`.

use scale::sequence::SequenceError;

use crate::input::{self, Encode, EncodeError, Lend};
use crate::results::{self, DecodeError};

/// The input of `pallet_subtensor.pallet.SubnetIdentityV3`.
#[derive(Debug, Clone, Copy)]
pub struct SubnetIdentityV3<'input> {
    /// The field `subnet_name`, of type `Vec<u8>`.
    pub subnet_name: &'input [u8],
    /// The field `github_repo`, of type `Vec<u8>`.
    pub github_repo: &'input [u8],
    /// The field `subnet_contact`, of type `Vec<u8>`.
    pub subnet_contact: &'input [u8],
    /// The field `subnet_url`, of type `Vec<u8>`.
    pub subnet_url: &'input [u8],
    /// The field `discord`, of type `Vec<u8>`.
    pub discord: &'input [u8],
    /// The field `description`, of type `Vec<u8>`.
    pub description: &'input [u8],
    /// The field `logo_url`, of type `Vec<u8>`.
    pub logo_url: &'input [u8],
    /// The field `additional`, of type `Vec<u8>`.
    pub additional: &'input [u8],
}

impl Encode for SubnetIdentityV3<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::elements_len(self.subnet_name.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.github_repo.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.subnet_contact.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.subnet_url.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.discord.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.description.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.logo_url.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.additional.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.subnet_name.len(), rest)?;
        rest = input::write_bytes(self.subnet_name, rest)?;
        rest = input::write_prefix(self.github_repo.len(), rest)?;
        rest = input::write_bytes(self.github_repo, rest)?;
        rest = input::write_prefix(self.subnet_contact.len(), rest)?;
        rest = input::write_bytes(self.subnet_contact, rest)?;
        rest = input::write_prefix(self.subnet_url.len(), rest)?;
        rest = input::write_bytes(self.subnet_url, rest)?;
        rest = input::write_prefix(self.discord.len(), rest)?;
        rest = input::write_bytes(self.discord, rest)?;
        rest = input::write_prefix(self.description.len(), rest)?;
        rest = input::write_bytes(self.description, rest)?;
        rest = input::write_prefix(self.logo_url.len(), rest)?;
        rest = input::write_bytes(self.logo_url, rest)?;
        rest = input::write_prefix(self.additional.len(), rest)?;
        rest = input::write_bytes(self.additional, rest)?;
        Ok(rest)
    }
}

impl<'input> SubnetIdentityV3<'input> {
    /// Decodes the whole record.
    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, DecodeError> {
        let (record, rest) = Self::read_prefix(encoded).map_err(DecodeError::Bytes)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(record)
    }

    /// Reads one byte record from the start of the encoding.
    pub(crate) fn read_prefix(
        encoded: &'input [u8],
    ) -> Result<(Self, &'input [u8]), SequenceError> {
        let rest = encoded;
        let (subnet_name, rest) = results::read_bytes(rest)?;
        let (github_repo, rest) = results::read_bytes(rest)?;
        let (subnet_contact, rest) = results::read_bytes(rest)?;
        let (subnet_url, rest) = results::read_bytes(rest)?;
        let (discord, rest) = results::read_bytes(rest)?;
        let (description, rest) = results::read_bytes(rest)?;
        let (logo_url, rest) = results::read_bytes(rest)?;
        let (additional, rest) = results::read_bytes(rest)?;
        Ok((
            Self {
                subnet_name,
                github_repo,
                subnet_contact,
                subnet_url,
                discord,
                description,
                logo_url,
                additional,
            },
            rest,
        ))
    }
}
