//! The call `AdminUtils::sudo_set_hashed_accounts_enabled`.

use scale::output::EncodeError;
use scale::primitive::{self, Primitive as _};

use crate::check::CheckedEncodeError;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_hashed_accounts_enabled` in its pallet.
pub const CALL_INDEX: u8 = 115;

/// The layout of the arguments of the call `AdminUtils::sudo_set_hashed_accounts_enabled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `enabled`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub enabled: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetHashedAccountsEnabledArguments` is 1 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetHashedAccountsEnabledArguments` is aligned to 1"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 3;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], CheckedEncodeError> {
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
        let (enabled_wire, after_enabled) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *enabled_wire = self.enabled.to_wire();
        rest = after_enabled;
        Ok(rest)
    }

    /// Validates every `bool` and `char` field of this layout.
    pub(crate) fn check(self) -> Result<Self, CheckedEncodeError> {
        if primitive::bool_from_byte(self.enabled).is_none() {
            return Err(CheckedEncodeError::Bool);
        }
        Ok(self)
    }
}
