//! The call `SubtensorModule::set_identity`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::set_identity` in its pallet.
pub const CALL_INDEX: u8 = 68;

/// The input of the arguments of the call `SubtensorModule::set_identity`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `name`, of type `Vec<u8>`.
    pub name: &'input [u8],
    /// The field `url`, of type `Vec<u8>`.
    pub url: &'input [u8],
    /// The field `github_repo`, of type `Vec<u8>`.
    pub github_repo: &'input [u8],
    /// The field `image`, of type `Vec<u8>`.
    pub image: &'input [u8],
    /// The field `discord`, of type `Vec<u8>`.
    pub discord: &'input [u8],
    /// The field `description`, of type `Vec<u8>`.
    pub description: &'input [u8],
    /// The field `additional`, of type `Vec<u8>`.
    pub additional: &'input [u8],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.name.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.url.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.github_repo.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.image.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.discord.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.description.len(), 1)?)?;
        size = input::add(size, input::elements_len(self.additional.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.name.len(), rest)?;
        rest = input::write_bytes(self.name, rest)?;
        rest = input::write_prefix(self.url.len(), rest)?;
        rest = input::write_bytes(self.url, rest)?;
        rest = input::write_prefix(self.github_repo.len(), rest)?;
        rest = input::write_bytes(self.github_repo, rest)?;
        rest = input::write_prefix(self.image.len(), rest)?;
        rest = input::write_bytes(self.image, rest)?;
        rest = input::write_prefix(self.discord.len(), rest)?;
        rest = input::write_bytes(self.discord, rest)?;
        rest = input::write_prefix(self.description.len(), rest)?;
        rest = input::write_bytes(self.description, rest)?;
        rest = input::write_prefix(self.additional.len(), rest)?;
        rest = input::write_bytes(self.additional, rest)?;
        Ok(rest)
    }
}
