//! The call `SubtensorModule::serve_prometheus`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::serve_prometheus` in its pallet.
pub const CALL_INDEX: u8 = 5;

/// The layout of the arguments of the call `SubtensorModule::serve_prometheus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `version`, of type `u32`.
    pub version: u32,
    /// The field `ip`, of type `u128`.
    pub ip: [u8; Self::IP_BYTES],
    /// The field `port`, of type `u16`.
    pub port: u16,
    /// The field `ip_type`, of type `u8`.
    pub ip_type: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 28,
    "`BittensorMetalNodeSubtensorSubtensorModuleServePrometheusArguments` is 28 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleServePrometheusArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 27;

    /// The elements of the field `ip`.
    pub const IP_BYTES: usize = 16;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.netuid.encode_into(rest)?;
        let (version_wire, after_version) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *version_wire = self.version.to_wire();
        rest = after_version;
        let (ip_wire, after_ip) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *ip_wire = self.ip;
        rest = after_ip;
        let (port_wire, after_port) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *port_wire = self.port.to_wire();
        rest = after_port;
        let (ip_type_wire, after_ip_type) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *ip_type_wire = self.ip_type.to_wire();
        rest = after_ip_type;
        Ok(rest)
    }
}
