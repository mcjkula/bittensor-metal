//! The call `Proxy::kill_safe_pure`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

/// The index of the pallet `Proxy` in the runtime.
pub const PALLET_INDEX: u8 = 16;

/// The index of the call `Proxy::kill_safe_pure` in its pallet.
pub const CALL_INDEX: u8 = 14;

/// The input of the arguments of the call `Proxy::kill_safe_pure`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `spawner`, of type `sp_runtime::multiaddress::MultiAddress`.
    pub spawner: MultiAddress<'input>,
    /// The field `proxy_type`, of type `subtensor_runtime_common::proxy::ProxyType`.
    pub proxy_type: ProxyType,
    /// The field `index`, of type `u16`.
    pub index: u16,
    /// The field `height`, of type `Compact<u32>`.
    pub height: u32,
    /// The field `ext_index`, of type `Compact<u32>`.
    pub ext_index: u32,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.spawner.encoded_len(lent)?)?;
        size = input::add(size, self.proxy_type.encoded_len(lent)?)?;
        size = input::add(size, 2)?;
        size = input::add(size, input::compact_len(u128::from(self.height)))?;
        size = input::add(size, input::compact_len(u128::from(self.ext_index)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.spawner.write(rest)?;
        rest = self.proxy_type.write(rest)?;
        rest = input::write_scalar(self.index, rest)?;
        rest = input::write_compact(u128::from(self.height), rest)?;
        rest = input::write_compact(u128::from(self.ext_index), rest)?;
        Ok(rest)
    }
}
