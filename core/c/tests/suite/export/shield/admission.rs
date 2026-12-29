//! Shared live Shield fixtures and reached-check admission test for all 19 Shield exports
//! (144 remaining census rows).

mod bind;
mod cursor;
mod seal;

use core::ptr::{self, NonNull};

use bittensor_c::crypto::account_ids::AccountId32;
use bittensor_c::shield::{
    ShieldEncryptSeed, ShieldEncryptedTransaction, ShieldOuterTransactionInput, ShieldTransaction,
    ShieldTransactionMeasurement, view,
};
use bittensor_c::slice::{MutSlice, SliceSlice};
use bittensor_c::status::Status;
use vectors::metadata_proof::{self, OuterCall};
use vectors::{shield, signing};

use crate::support::fixture;
use crate::support::live::{LiveProof, LiveSigning};
use crate::support::slots::{Ed25519Signer, NodeList, Room};

/// Pallet and call indices of `MevShield::submit_encrypted` in the pinned metadata.
const SUBMIT_ENCRYPTED: [u8; 2] = [30, 1];

/// Bytes of scratch required by Shield bind and encrypt calls.
const SHIELD_SCRATCH: usize = bittensor_c::shield::bt_shield_scratch_len();

/// Bytes reserved when encoding inner or outer signing messages.
const MESSAGE_ROOM: usize = 512;

/// Deterministic encryption seed for live Shield frames.
const ENCRYPT_SEED: ShieldEncryptSeed =
    ShieldEncryptSeed { encapsulation_seed: [0x31; 32], nonce: [0x42; 24] };

/// Owned outer Shield transaction inputs together with fixed-address node descriptors.
#[derive(Debug)]
struct OuterFixture {
    /// Encoded outer extension values.
    extension: Room,
    /// Encoded outer implicit values.
    implicit: Room,
    /// Encoded outer mortal header.
    encoded_header: Room,
    /// Owned trie state proof nodes.
    #[expect(
        dead_code,
        reason = "keeps trie proof nodes alive while node_slices holds raw pointers into them"
    )]
    nodes: NodeList,
    /// Fixed-address array of [`bittensor_c::slice::Slice`] descriptors referencing [`Self::nodes`].
    node_slices: Room,
    /// Number of state proof nodes.
    node_count: usize,
    /// Outer signer account.
    account: AccountId32,
}

/// A live address-bound [`ShieldTransaction`] with every buffer it retains.
#[derive(Debug)]
pub(crate) struct LiveShield {
    /// Retained inner signing transaction.
    signing: LiveSigning,
    /// Retained outer values and state proof nodes.
    #[expect(
        dead_code,
        reason = "keeps outer buffers alive while the Shield handle borrows raw pointers into them"
    )]
    outer: OuterFixture,
    /// Measurement reported at initialization.
    measurement: ShieldTransactionMeasurement,
    /// Address-bound Shield workspace with trailing headroom.
    workspace: Room,
}

/// A live address-bound [`ShieldEncryptedTransaction`] sharing its [`LiveShield`] workspace.
#[derive(Debug)]
pub(crate) struct LiveEncrypted {
    /// Underlying workspace, now in encrypted state.
    shield: LiveShield,
}

impl OuterFixture {
    /// Builds outer Shield values from the recorded vectors for `account`.
    fn recorded(account: &AccountId32) -> Self {
        let outer_row = shield::TRANSACTION.rows().next().unwrap();
        let header_row = signing::TRANSACTION.rows().next().unwrap();
        let extension = Room::copy_of(&fixture::field(&outer_row, "outer_extension"));
        let implicit = Room::copy_of(&fixture::field(&outer_row, "outer_implicit"));
        let encoded_header = Room::copy_of(&fixture::field(&header_row, "encoded_header"));
        let nodes = NodeList::from_row(&outer_row, "state_proof_nodes");
        let descriptors = nodes.descriptors();
        let bytes = size_of_val(descriptors.as_slice());
        let node_slices = Room::with_capacity(bytes, bytes, 0);
        // SAFETY: `node_slices` is 64-byte aligned, holds `bytes` bytes, and is disjoint from
        // `descriptors`.
        unsafe {
            ptr::copy_nonoverlapping(descriptors.as_ptr().cast::<u8>(), node_slices.start(), bytes);
        }
        Self {
            extension,
            implicit,
            encoded_header,
            nodes,
            node_slices,
            node_count: descriptors.len(),
            account: *account,
        }
    }

    /// Returns the C input struct referencing these outer values.
    const fn input(&self) -> ShieldOuterTransactionInput {
        ShieldOuterTransactionInput {
            extension: self.extension.slice(),
            implicit: self.implicit.slice(),
            encoded_header: self.encoded_header.slice(),
            state_proof_nodes: SliceSlice {
                ptr: self.node_slices.start().cast_const().cast(),
                len: self.node_count,
            },
            account: self.account,
        }
    }
}

/// Opens a [`LiveSigning`] whose recorded proof covers the Shield outer call.
fn open_shield_inner(account: &AccountId32) -> LiveSigning {
    let current_row = metadata_proof::CURRENT.rows().next().unwrap();
    let call = fixture::field(&current_row, "call");
    let outer_row = shield::TRANSACTION.rows().next().unwrap();
    let outer_extension = fixture::field(&outer_row, "outer_extension");
    let outer_implicit = fixture::field(&outer_row, "outer_implicit");
    let outer_call = OuterCall {
        call: SUBMIT_ENCRYPTED,
        extension: &outer_extension,
        implicit: &outer_implicit,
    };
    let proof = LiveProof::for_signing(&call, Some(&outer_call));
    LiveSigning::open(proof, account, None)
}

impl LiveShield {
    /// Wraps an already-initialized Shield workspace with its retained inner transaction and outer
    /// values.
    const fn from_initialized(
        signing: LiveSigning,
        outer: OuterFixture,
        measurement: ShieldTransactionMeasurement,
        workspace: Room,
    ) -> Self {
        Self { signing, outer, measurement, workspace }
    }

    /// Returns the address-bound [`ShieldTransaction`] handle pointer.
    fn handle(&self) -> Option<NonNull<ShieldTransaction>> {
        self.workspace.handle()
    }

    /// Returns the address-bound workspace backing.
    const fn workspace(&self) -> &Room {
        &self.workspace
    }

    /// Returns the local call type id of the outer proof.
    fn call_type_id(&self) -> u32 {
        self.signing.call_type_id()
    }

    /// Encodes and returns the inner signing message.
    fn inner_signing_message(&self) -> Vec<u8> {
        let mut buffer = vec![0_u8; MESSAGE_ROOM];
        let mut written = 0_usize;
        let output = MutSlice { ptr: buffer.as_mut_ptr(), len: buffer.len() };
        // SAFETY: the handle is live and `out` and `written` are disjoint writable destinations.
        let status = unsafe {
            view::bt_shield_transaction_inner_signing_message_encode(
                self.handle(),
                output,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status, Status::Ok, "inner signing message encodes");
        buffer.truncate(written);
        buffer
    }
}

impl LiveEncrypted {
    /// Returns the address-bound [`ShieldEncryptedTransaction`] handle pointer.
    fn handle(&self) -> Option<NonNull<ShieldEncryptedTransaction>> {
        self.shield.workspace.handle()
    }

    /// Returns the address-bound workspace backing.
    const fn workspace(&self) -> &Room {
        &self.shield.workspace
    }

    /// Returns the measurement reported when the underlying Shield transaction opened.
    const fn measurement(&self) -> ShieldTransactionMeasurement {
        self.shield.measurement
    }

    /// Returns the local call type id of the outer proof.
    fn call_type_id(&self) -> u32 {
        self.shield.call_type_id()
    }

    /// Encodes and returns the outer signing message.
    fn outer_signing_message(&self) -> Vec<u8> {
        let mut buffer = vec![0_u8; MESSAGE_ROOM];
        let mut written = 0_usize;
        let output = MutSlice { ptr: buffer.as_mut_ptr(), len: buffer.len() };
        // SAFETY: the handle is live and `out` and `written` are disjoint writable destinations.
        let status = unsafe {
            bittensor_c::shield::seal::bt_shield_encrypted_transaction_outer_signing_message_encode(
                self.handle(),
                output,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status, Status::Ok, "outer signing message encodes");
        buffer.truncate(written);
        buffer
    }
}

#[test]
fn shield_transaction_and_cursor_exports_reject_null_and_overlapping_arguments() {
    let signer = Ed25519Signer::from_byte(0x42);
    let account = signer.account();
    let shield = bind::check_init_and_open(&account);
    cursor::check_initial(&shield);
    let encrypted = seal::check_encrypt_all(&signer, shield);
    cursor::check_encrypted(&encrypted);
    seal::check_in_place_all(&signer, &encrypted);
}
