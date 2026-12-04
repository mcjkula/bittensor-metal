//! The call `AdminUtils::sudo_toggle_evm_precompile`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_admin_utils::pallet::precompile_enum::PrecompileEnum;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_toggle_evm_precompile` in its pallet.
pub const CALL_INDEX: u8 = 62;

/// The input of the arguments of the call `AdminUtils::sudo_toggle_evm_precompile`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `precompile_id`, of type `pallet_admin_utils::pallet::PrecompileEnum`.
    pub precompile_id: PrecompileEnum,
    /// The field `enabled`, of type `bool`.
    pub enabled: u8,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.precompile_id.encoded_len(lent)?)?;
        let _: bool = input::check_bool(self.enabled)?;
        size = input::add(size, 1)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.precompile_id.write(rest)?;
        rest = input::write_scalar(self.enabled, rest)?;
        Ok(rest)
    }
}
