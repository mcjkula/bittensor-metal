//! The call `SubtensorModule::associate_evm_key`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::primitive_types::h160;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::associate_evm_key` in its pallet.
pub const CALL_INDEX: u8 = 93;

/// The layout of the arguments of the call `SubtensorModule::associate_evm_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `evm_key`, of type `primitive_types::H160`.
    pub evm_key: h160::H160,
    /// The field `block_number`, of type `u64`.
    pub block_number: u64,
    /// The field `signature`, of type `[u8; 65]`.
    pub signature: [u8; Self::SIGNATURE_BYTES],
}

const _: () = assert!(
    size_of::<Arguments>() == 104,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociateEvmKeyArguments` is 104 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociateEvmKeyArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 97;

    /// The elements of the field `signature`.
    pub const SIGNATURE_BYTES: usize = 65;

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
        rest = self.evm_key.encode_into(rest)?;
        let (block_number_wire, after_block_number) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *block_number_wire = self.block_number.to_wire();
        rest = after_block_number;
        let (signature_wire, after_signature) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *signature_wire = self.signature;
        rest = after_signature;
        Ok(rest)
    }
}
