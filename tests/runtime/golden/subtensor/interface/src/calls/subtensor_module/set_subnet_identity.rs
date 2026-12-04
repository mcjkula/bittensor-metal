//! The call `SubtensorModule::set_subnet_identity`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::set_subnet_identity` in its pallet.
pub const CALL_INDEX: u8 = 78;

/// The input of the arguments of the call `SubtensorModule::set_subnet_identity`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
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

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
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
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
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
