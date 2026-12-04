//! The call `SubtensorModule::pow_register`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::pow_register` in its pallet.
pub const CALL_INDEX: u8 = 152;

/// The layout of the arguments of the call `SubtensorModule::pow_register`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `work_block`, of type `u64`.
    pub work_block: u64,
    /// The field `nonce`, of type `u64`.
    pub nonce: u64,
    /// The field `work`, of type `[u8; 32]`.
    pub work: [u8; Self::WORK_BYTES],
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
}

const _: () = assert!(
    size_of::<Arguments>() == 88,
    "`BittensorMetalNodeSubtensorSubtensorModulePowRegisterArguments` is 88 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModulePowRegisterArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 84;

    /// The elements of the field `work`.
    pub const WORK_BYTES: usize = 32;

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
        let (work_block_wire, after_work_block) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *work_block_wire = self.work_block.to_wire();
        rest = after_work_block;
        let (nonce_wire, after_nonce) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *nonce_wire = self.nonce.to_wire();
        rest = after_nonce;
        let (work_wire, after_work) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *work_wire = self.work;
        rest = after_work;
        rest = self.hotkey.encode_into(rest)?;
        Ok(rest)
    }
}
