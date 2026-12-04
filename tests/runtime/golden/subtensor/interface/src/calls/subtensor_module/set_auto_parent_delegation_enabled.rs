//! The call `SubtensorModule::set_auto_parent_delegation_enabled`.

use scale::output::EncodeError;
use scale::primitive::{self, Primitive as _};

use crate::check::CheckedEncodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::set_auto_parent_delegation_enabled` in its pallet.
pub const CALL_INDEX: u8 = 135;

/// The layout of the arguments of the call
/// `SubtensorModule::set_auto_parent_delegation_enabled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `enabled`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub enabled: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 33,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetAutoParentDelegationEnabledArguments` is 33 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetAutoParentDelegationEnabledArguments` is aligned to 1"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 35;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], CheckedEncodeError> {
        let _ = self.check()?;
        if output.len() < Self::ENCODED_BYTES {
            return Err(CheckedEncodeError::Output(EncodeError::OutputTooSmall));
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.hotkey.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        let (enabled_wire, after_enabled) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *enabled_wire = self.enabled.to_wire();
        rest = after_enabled;
        Ok(rest)
    }

    /// Validates every `bool` and `char` field of this layout.
    pub(crate) fn check(&self) -> Result<&Self, CheckedEncodeError> {
        if primitive::bool_from_byte(self.enabled).is_none() {
            return Err(CheckedEncodeError::Bool);
        }
        Ok(self)
    }
}
