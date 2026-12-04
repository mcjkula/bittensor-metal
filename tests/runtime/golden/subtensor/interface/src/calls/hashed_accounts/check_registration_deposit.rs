//! The call `HashedAccounts::check_registration_deposit`.

use scale::output::EncodeError;

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `HashedAccounts` in the runtime.
pub const PALLET_INDEX: u8 = 33;

/// The index of the call `HashedAccounts::check_registration_deposit` in its pallet.
pub const CALL_INDEX: u8 = 5;

/// The layout of the arguments of the call `HashedAccounts::check_registration_deposit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `max_deposit`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub max_deposit: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorHashedAccountsCheckRegistrationDepositArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorHashedAccountsCheckRegistrationDepositArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 10;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.max_deposit.encode_into(rest)?;
        Ok(rest)
    }
}
