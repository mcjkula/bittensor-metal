//! The call `Proxy::create_protected_pure`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

/// The index of the pallet `Proxy` in the runtime.
pub const PALLET_INDEX: u8 = 16;

/// The index of the call `Proxy::create_protected_pure` in its pallet.
pub const CALL_INDEX: u8 = 12;

/// The input of the arguments of the call `Proxy::create_protected_pure`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `proxy_type`, of type `subtensor_runtime_common::proxy::ProxyType`.
    pub proxy_type: ProxyType,
    /// The field `delay`, of type `u32`.
    pub delay: u32,
    /// The field `index`, of type `u16`.
    pub index: u16,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.proxy_type.encoded_len(lent)?)?;
        size = input::add(size, 4)?;
        size = input::add(size, 2)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.proxy_type.write(rest)?;
        rest = input::write_scalar(self.delay, rest)?;
        rest = input::write_scalar(self.index, rest)?;
        Ok(rest)
    }
}
