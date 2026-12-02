//! The `HashedAccounts::EvmAliases` exports: storage-key encoding and storage-proof verification.
//!
//! Retains zero post-quantum cryptographic code.

use core::ptr::NonNull;

use subtensor::evm_aliases::{self, AliasError};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::evm::H160;
use crate::metadata::storage::{self, LentNodes};
use crate::range::{Extent, Separated};
use crate::slice::{SliceSlice, UnalignedElements};
use crate::status::Status;

/// Binding kind for an absent `HashedAccounts::EvmAliases` entry (legacy Frontier mapping).
pub const EVM_BINDING_LEGACY: u8 = 0;

/// Binding kind for a present `HashedAccounts::EvmAliases` entry (permanently bound native owner).
pub const EVM_BINDING_BOUND: u8 = 1;

/// Resolved `HashedAccounts::EvmAliases` binding (`BittensorMetalSubtensorEvmAccountBinding`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct EvmAccountBinding {
    /// Active 32-byte native `AccountId32`.
    pub account_id: AccountId32,
    /// `BITTENSOR_METAL_SUBTENSOR_EVM_BINDING_LEGACY` (`0`) or
    /// `BITTENSOR_METAL_SUBTENSOR_EVM_BINDING_BOUND` (`1`).
    pub kind: u8,
}

const _: () = assert!(
    size_of::<EvmAccountBinding>() == evm_aliases::ACCOUNT_ID_BYTES + 1
        && align_of::<EvmAccountBinding>() == 1,
    "EvmAccountBinding is 33 bytes at alignment 1 with no padding",
);

/// Encodes the 68-byte `HashedAccounts::EvmAliases` storage key for `*address` into `output_key`.
///
/// # Safety
///
/// `address`, when not null, is readable; `output_key`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_evm_alias_storage_key(
    address: Option<NonNull<H160>>,
    output_key: Option<NonNull<[u8; evm_aliases::STORAGE_KEY_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { storage_key(address, output_key) })
}

/// Verifies a storage proof of `HashedAccounts::EvmAliases(*address)` against `*state_root` and
/// writes the resolved account binding into `output_binding`.
///
/// # Safety
///
/// `state_root` and `address`, when not null, are readable; `proof_nodes` and every node lend
/// readable bytes; `output_binding`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_evm_alias_verify_binding(
    state_root: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    proof_nodes: SliceSlice,
    output_binding: Option<NonNull<EvmAccountBinding>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_binding(state_root, address, proof_nodes, output_binding) })
}

/// Maps `EvmAliases` errors to C API statuses.
const fn alias_status(failure: AliasError) -> Status {
    match failure {
        AliasError::ZeroAddress => Status::InvalidArgument,
        AliasError::InvalidValue | AliasError::AliasMismatch => Status::MetadataMalformed,
        AliasError::Proof(trie_error) => storage::trie_status(trie_error),
    }
}

/// [`bittensor_metal_subtensor_evm_alias_storage_key`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_evm_alias_storage_key`].
unsafe fn storage_key(
    address: Option<NonNull<H160>>,
    output_key: Option<NonNull<[u8; evm_aliases::STORAGE_KEY_BYTES]>>,
) -> Result<(), Status> {
    let address = admission::admitted(address)?;
    let output = admission::admitted(output_key)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(address))])?;
    // SAFETY: `address` is admitted and separated from `output`; alignment is 1.
    let H160 { bytes } = unsafe { address.as_ref() };
    let key = evm_aliases::storage_key(bytes);
    // SAFETY: `output` is admitted and separated from `address`.
    unsafe { admission::put(output, key) };
    Ok(())
}

/// [`bittensor_metal_subtensor_evm_alias_verify_binding`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_evm_alias_verify_binding`].
unsafe fn verify_binding(
    state_root: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    proof_nodes: SliceSlice,
    output_binding: Option<NonNull<EvmAccountBinding>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(output_binding)];
    let lent = [Extent::pointee(state_root), Extent::pointee(address), proof_nodes.extent()];
    let separated = admission::validate_writable(&writable)?;
    let mut separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: the descriptor extent is admitted, and the caller lends its slices.
    let descriptors = unsafe { UnalignedElements::try_new(proof_nodes.ptr, proof_nodes.len) }
        .map_err(Status::extent)?;
    for node in descriptors {
        separated = admission::check_one_borrowed(&writable, node.extent(), separated)?;
    }
    let Separated { .. } = separated;
    let state_root = admission::admitted(state_root)?;
    let address = admission::admitted(address)?;
    let output = admission::admitted(output_binding)?;
    // SAFETY: the caller guarantees the proof node slices are readable.
    let slices = unsafe { storage::slices_of(proof_nodes) }?;
    // SAFETY: `state_root` and `address` are admitted and separated from `output`; alignment is 1.
    let H256 { bytes: root } = unsafe { state_root.as_ref() };
    // SAFETY: as above.
    let H160 { bytes: addr } = unsafe { address.as_ref() };
    let nodes = LentNodes::new(slices);
    let binding = evm_aliases::verify_binding(root, addr, &nodes).map_err(alias_status)?;
    let encoded = match binding {
        evm_aliases::EvmAccountBinding::Legacy(owner) => {
            EvmAccountBinding { account_id: AccountId32 { bytes: owner }, kind: EVM_BINDING_LEGACY }
        }
        evm_aliases::EvmAccountBinding::Bound(owner) => {
            EvmAccountBinding { account_id: AccountId32 { bytes: owner }, kind: EVM_BINDING_BOUND }
        }
    };
    // SAFETY: `output` is admitted and separated from every input; written only on Ok.
    unsafe { admission::put(output, encoded) };
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::mem;

    use metadata::trie::node;
    use scale::compact;

    use super::*;
    use crate::slice::Slice;

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
    fn evm_alias_storage_key_and_verify_binding_accept_uninit_outputs() {
        let owner = [0x11_u8; 32];
        let address = H160 { bytes: [0x11_u8; 20] };
        let mut key_uninit = mem::MaybeUninit::<[u8; 68]>::uninit();
        // SAFETY: buffers are distinct.
        let key_status = unsafe {
            bittensor_metal_subtensor_evm_alias_storage_key(
                Some(NonNull::from(&address)),
                NonNull::new(key_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(key_status, Status::Ok);
        // SAFETY: initialized above.
        let key = unsafe { key_uninit.assume_init() };
        assert_eq!(key, evm_aliases::storage_key(&address.bytes));

        let mut leaf = Vec::with_capacity(2 + 68 + 1 + 32);
        leaf.push(0x7F);
        leaf.push(73);
        leaf.extend_from_slice(&key);
        let mut len_buf = [0_u8; compact::MAX_ENCODED_BYTES];
        let len_bytes = compact::encode_into(32, &mut len_buf).unwrap();
        leaf.extend_from_slice(&len_buf[..len_bytes]);
        leaf.extend_from_slice(&owner);
        let root = H256 { bytes: node::hash(&leaf) };
        let node_slices = [Slice { ptr: leaf.as_ptr(), len: leaf.len() }];
        let proof = SliceSlice { ptr: node_slices.as_ptr(), len: node_slices.len() };
        let mut binding_uninit = mem::MaybeUninit::<EvmAccountBinding>::uninit();
        // SAFETY: buffers are distinct.
        let bound_status = unsafe {
            bittensor_metal_subtensor_evm_alias_verify_binding(
                Some(NonNull::from(&root)),
                Some(NonNull::from(&address)),
                proof,
                NonNull::new(binding_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(bound_status, Status::Ok);
        // SAFETY: initialized above.
        let binding = unsafe { binding_uninit.assume_init() };
        assert_eq!(binding.kind, EVM_BINDING_BOUND);
        assert_eq!(binding.account_id.bytes, owner);

        // Absent proof returns legacy Frontier binding.
        let empty = [0_u8];
        let empty_root = H256 { bytes: node::hash(&empty) };
        let empty_slices = [Slice { ptr: empty.as_ptr(), len: empty.len() }];
        let empty_proof = SliceSlice { ptr: empty_slices.as_ptr(), len: empty_slices.len() };
        let mut legacy = EvmAccountBinding { account_id: AccountId32 { bytes: [0; 32] }, kind: 9 };
        // SAFETY: buffers are distinct.
        let legacy_status = unsafe {
            bittensor_metal_subtensor_evm_alias_verify_binding(
                Some(NonNull::from(&empty_root)),
                Some(NonNull::from(&address)),
                empty_proof,
                Some(NonNull::from(&mut legacy)),
            )
        };
        assert_eq!(legacy_status, Status::Ok);
        assert_eq!(legacy.kind, EVM_BINDING_LEGACY);
        assert_eq!(legacy.account_id.bytes, evm_aliases::legacy_account_id(&address.bytes));
    }
}
