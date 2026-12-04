//! The call `SubtensorModule::serve_axon_tls`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::serve_axon_tls` in its pallet.
pub const CALL_INDEX: u8 = 40;

/// The input of the arguments of the call `SubtensorModule::serve_axon_tls`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `version`, of type `u32`.
    pub version: u32,
    /// The field `ip`, of type `u128`.
    pub ip: [u8; 16],
    /// The field `port`, of type `u16`.
    pub port: u16,
    /// The field `ip_type`, of type `u8`.
    pub ip_type: u8,
    /// The field `protocol`, of type `u8`.
    pub protocol: u8,
    /// The field `placeholder1`, of type `u8`.
    pub placeholder1: u8,
    /// The field `placeholder2`, of type `u8`.
    pub placeholder2: u8,
    /// The field `certificate`, of type `Vec<u8>`.
    pub certificate: &'input [u8],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, 4)?;
        size = input::add(size, input::array_len(16, 1)?)?;
        size = input::add(size, 2)?;
        size = input::add(size, 1)?;
        size = input::add(size, 1)?;
        size = input::add(size, 1)?;
        size = input::add(size, 1)?;
        size = input::add(size, input::elements_len(self.certificate.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = input::write_scalar(self.version, rest)?;
        rest = input::write_bytes(&self.ip, rest)?;
        rest = input::write_scalar(self.port, rest)?;
        rest = input::write_scalar(self.ip_type, rest)?;
        rest = input::write_scalar(self.protocol, rest)?;
        rest = input::write_scalar(self.placeholder1, rest)?;
        rest = input::write_scalar(self.placeholder2, rest)?;
        rest = input::write_prefix(self.certificate.len(), rest)?;
        rest = input::write_bytes(self.certificate, rest)?;
        Ok(rest)
    }
}
