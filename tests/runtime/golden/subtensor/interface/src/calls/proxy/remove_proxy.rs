//! The call `Proxy::remove_proxy`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

/// The index of the pallet `Proxy` in the runtime.
pub const PALLET_INDEX: u8 = 16;

/// The index of the call `Proxy::remove_proxy` in its pallet.
pub const CALL_INDEX: u8 = 2;

/// The input of the arguments of the call `Proxy::remove_proxy`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `delegate`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub delegate: MultiAddress<'input>,
    /// The field `proxy_type`, of type `subtensor_runtime_common::proxy::ProxyType`.
    pub proxy_type: ProxyType,
    /// The field `delay`, of type `u32`.
    pub delay: u32,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.delegate.encoded_len(lent)?)?;
        size = input::add(size, self.proxy_type.encoded_len(lent)?)?;
        size = input::add(size, 4)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.delegate.write(rest)?;
        rest = self.proxy_type.write(rest)?;
        rest = input::write_scalar(self.delay, rest)?;
        Ok(rest)
    }
}
