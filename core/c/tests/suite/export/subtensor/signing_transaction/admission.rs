//! Reached null and overlap checks on live frames for all eight
//! `c::subtensor::signing_transaction` exports (104 census rows).

use core::ptr::{self, NonNull};

use c::crypto::account_ids::AccountId32;
use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::slice::{MutSlice, Scratch, SliceSlice};
use c::status::Status;
use c::subtensor::call_preimage::{self, CallPreimageCursor};
use c::subtensor::signing_transaction::{
    self, CallPreimageInput, CallPreimageInputSlice, MortalityView, SigningTransaction,
    SigningTransactionInput, SigningTransactionMeasurement,
};

use crate::support;
use crate::support::live::{LiveProof, LiveSigning, PreimageFixture, SigningHeader};
use crate::support::slots::{self, Ed25519Signer, Room, Scheme, Slots};

/// Bytes reserved for a signing message output buffer.
const MESSAGE_ROOM: usize = 512;

const _: () =
    assert!(MESSAGE_ROOM <= slots::HEADROOM, "message output fits within handle headroom");

/// Number of pointer-bearing parameters of `bittensor_metal_subtensor_signing_transaction_init`.
const INIT_ARGS: usize = 6;

/// Indices of parameters whose overlaps are checked in `signing_transaction_init`.
const INIT_MOVED: [usize; 5] = [0, 2, 3, 4, 5];

/// Indices of parameters whose overlaps are checked in `signed_extrinsic_*_in_place_encode`.
const SIGNED_MOVED: [usize; 3] = [0, 2, 3];

/// Live parameters for `bittensor_metal_subtensor_signing_transaction_init`.
struct InitFixture {
    /// Available proof transaction handle.
    proof: LiveProof,
    /// Owned header and runtime-upgrade proof nodes.
    header: SigningHeader,
    /// Owned call preimage fixture.
    preimage: PreimageFixture,
    /// Measured workspace and scratch sizes.
    measured: SigningTransactionMeasurement,
    /// Dedicated workspace backing with trailing headroom, initialized with [`MARKER`].
    workspace: Room,
    /// Six aligned slots for argument backing and overlap tests.
    slots: Slots,
}

impl InitFixture {
    /// Prepares a live proof transaction, non-empty preimage input, and aligned argument slots.
    fn new(account: &AccountId32) -> Self {
        let proof = LiveProof::for_signing(&PreimageFixture::root_call(), None);
        let header = SigningHeader::recorded();
        let preimage = PreimageFixture::recorded();
        let node_slices = header.node_descriptors();
        let preimage_input = preimage.input();
        let mut measured = SigningTransactionMeasurement {
            workspace: 0,
            scratch: 0,
            signed_extrinsic_ed25519: 0,
            signed_extrinsic_sr25519: 0,
            signed_extrinsic_ecdsa: 0,
        };
        let input = SigningTransactionInput {
            account: *account,
            encoded_header: header.header_slice(),
            last_runtime_upgrade_proof_nodes: SliceSlice {
                ptr: node_slices.as_ptr(),
                len: node_slices.len(),
            },
            preimage_calls: CallPreimageInputSlice { ptr: &raw const preimage_input, len: 1 },
        };
        // SAFETY: measuring call with empty workspace and null `out_signing_transaction` writes
        // only `measured`.
        let status = unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_init(
                proof.handle(),
                Some(NonNull::from(&input)),
                Scratch { ptr: ptr::null_mut(), len: 0 },
                MutSlice { ptr: ptr::null_mut(), len: 0 },
                Some(NonNull::from(&mut measured)),
                None,
            )
        };
        assert_eq!(status, Status::InsufficientWorkspace);
        assert!(measured.workspace > 0 && measured.scratch > 0);
        let stride = header
            .header_slice()
            .len
            .max(size_of_val(node_slices.as_slice()))
            .max(measured.scratch)
            .max(measured.workspace)
            .max(size_of::<SigningTransactionInput>())
            .max(size_of::<SigningTransactionMeasurement>())
            .max(size_of::<CallPreimageInput>());
        assert!(stride <= slots::HEADROOM);
        let workspace = Room::with_capacity(
            measured.workspace,
            measured.workspace.checked_add(slots::HEADROOM).unwrap(),
            support::MARKER,
        );
        let slots = Slots::new(6, stride);
        slots.put_slice(1, &node_slices);
        slots.put_value(2, preimage_input);
        let stored_input = SigningTransactionInput {
            account: *account,
            encoded_header: header.header_slice(),
            last_runtime_upgrade_proof_nodes: SliceSlice {
                ptr: slots.ptr(1).cast_const().cast(),
                len: node_slices.len(),
            },
            preimage_calls: CallPreimageInputSlice {
                ptr: slots.ptr(2).cast_const().cast(),
                len: 1,
            },
        };
        slots.put_value(0, stored_input);
        Self { proof, header, preimage, measured, workspace, slots }
    }

    /// Invokes `signing_transaction_init` with `pointers[0..6]`.
    fn call(&self, pointers: &[*mut u8; INIT_ARGS]) -> Status {
        let transaction = NonNull::new(pointers[0].cast());
        let input = NonNull::new(pointers[1].cast());
        let proof_scratch = Scratch { ptr: pointers[2], len: self.measured.scratch };
        let workspace = MutSlice { ptr: pointers[3], len: self.measured.workspace };
        let out_measurement = NonNull::new(pointers[4].cast());
        let out_signing = NonNull::new(pointers[5].cast());
        // SAFETY: every non-null pointer lies in `self.proof`, `self.header`, `self.workspace`,
        // or `self.slots` with room for its extent, and overlaps reject before any write.
        unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_init(
                transaction,
                input,
                proof_scratch,
                workspace,
                out_measurement,
                out_signing,
            )
        }
    }

    /// Returns the valid disjoint argument pointers `[0..6]`.
    fn defaults(&self) -> [*mut u8; INIT_ARGS] {
        [
            self.proof.workspace().start(),
            self.slots.ptr(0),
            self.slots.ptr(3),
            self.workspace.start(),
            self.slots.ptr(4),
            self.slots.ptr(5),
        ]
    }
}

/// Checks all 49 census rows for `signing_transaction_init` and returns the live handle opened by
/// the disjoint `Status::Ok` control.
#[track_caller]
fn check_init_and_open(account: &AccountId32) -> LiveSigning {
    let fixture = InitFixture::new(account);
    let defaults = fixture.defaults();
    let before_slots = fixture.slots.snapshot();
    let before_proof = fixture.proof.workspace().snapshot();
    let before_workspace = fixture.workspace.snapshot();
    for null_arg in 0..INIT_ARGS {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        assert_eq!(
            fixture.call(&pointers),
            Status::InvalidArgument,
            "signing_transaction_init null {null_arg}"
        );
        fixture.slots.assert_unchanged(&before_slots, "signing_transaction_init null");
        fixture.proof.workspace().assert_unchanged(&before_proof, "signing_transaction_init null");
        fixture.workspace.assert_unchanged(&before_workspace, "signing_transaction_init null");
    }
    for moved in INIT_MOVED {
        for peer in 0..INIT_ARGS {
            if moved == peer {
                continue;
            }
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            let expected =
                if moved == 0 { Status::InvalidArgument } else { Status::OverlappingRanges };
            assert_eq!(
                fixture.call(&pointers),
                expected,
                "signing_transaction_init overlap {moved} onto {peer}"
            );
            fixture.slots.assert_unchanged(&before_slots, "signing_transaction_init overlap");
            fixture
                .proof
                .workspace()
                .assert_unchanged(&before_proof, "signing_transaction_init overlap");
            fixture
                .workspace
                .assert_unchanged(&before_workspace, "signing_transaction_init overlap");
        }
    }
    assert_eq!(fixture.call(&defaults), Status::Ok);
    assert_eq!(fixture.slots.read_value::<SigningTransactionMeasurement>(4), fixture.measured);
    assert_eq!(
        fixture.slots.read_value::<Option<NonNull<SigningTransaction>>>(5),
        fixture.workspace.handle()
    );
    LiveSigning::from_initialized(
        fixture.proof,
        fixture.header,
        Some(fixture.preimage),
        &fixture.measured,
        fixture.workspace,
    )
}

/// Checks null, overlap, and disjoint control for a two-argument `(transaction, out)` export.
#[track_caller]
fn check_two_arg_view<Out: Copy>(
    signing: &LiveSigning,
    export: unsafe extern "C" fn(
        Option<NonNull<SigningTransaction>>,
        Option<NonNull<Out>>,
    ) -> Status,
) -> Out {
    let slots = Slots::new(1, size_of::<Out>());
    assert!(size_of::<Out>() <= slots::HEADROOM);
    let before_slots = slots.snapshot();
    let before_signing = signing.workspace().snapshot();
    // SAFETY: null transaction with valid writable destination.
    assert_eq!(unsafe { export(None, slots.at(0)) }, Status::InvalidArgument);
    slots.assert_unchanged(&before_slots, "null transaction");
    // SAFETY: live transaction with null destination.
    assert_eq!(unsafe { export(signing.handle(), None) }, Status::InvalidArgument);
    signing.workspace().assert_unchanged(&before_signing, "null out");
    // SAFETY: destination placed at the transaction workspace, which has headroom for `Out`.
    let overlapped = unsafe { export(signing.handle(), signing.workspace().handle()) };
    assert_eq!(overlapped, Status::OverlappingRanges);
    slots.assert_unchanged(&before_slots, "overlap out onto transaction");
    signing.workspace().assert_unchanged(&before_signing, "overlap out onto transaction");
    // SAFETY: live transaction and disjoint aligned destination.
    assert_eq!(unsafe { export(signing.handle(), slots.at(0)) }, Status::Ok);
    slots.read_value(0)
}

/// Checks all 7 census rows plus disjoint control for `signing_message_encode`.
#[track_caller]
fn check_signing_message(signing: &LiveSigning) {
    let slots = Slots::new(2, MESSAGE_ROOM);
    let defaults = [signing.workspace().start(), slots.ptr(0), slots.ptr(1)];
    let before_slots = slots.snapshot();
    let before_signing = signing.workspace().snapshot();
    for null_arg in 0..3 {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        // SAFETY: non-null pointers lie in `signing` or `slots`; null is rejected before writes.
        let status = unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_signing_message_encode(
                NonNull::new(pointers[0].cast()),
                MutSlice { ptr: pointers[1], len: MESSAGE_ROOM },
                NonNull::new(pointers[2].cast()),
            )
        };
        assert_eq!(status, Status::InvalidArgument, "signing_message null {null_arg}");
        slots.assert_unchanged(&before_slots, "signing_message null");
        signing.workspace().assert_unchanged(&before_signing, "signing_message null");
    }
    for moved in [1_usize, 2] {
        for peer in 0..3 {
            if moved == peer {
                continue;
            }
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            // SAFETY: overlapped ranges fit inside their target buffers and reject before writes.
            let status = unsafe {
                signing_transaction::bittensor_metal_subtensor_signing_transaction_signing_message_encode(
                    NonNull::new(pointers[0].cast()),
                    MutSlice { ptr: pointers[1], len: MESSAGE_ROOM },
                    NonNull::new(pointers[2].cast()),
                )
            };
            assert_eq!(status, Status::OverlappingRanges, "signing_message {moved} onto {peer}");
            slots.assert_unchanged(&before_slots, "signing_message overlap");
            signing.workspace().assert_unchanged(&before_signing, "signing_message overlap");
        }
    }
    // SAFETY: all three arguments are valid and disjoint.
    let status = unsafe {
        signing_transaction::bittensor_metal_subtensor_signing_transaction_signing_message_encode(
            signing.handle(),
            MutSlice { ptr: slots.ptr(0), len: MESSAGE_ROOM },
            slots.at(1),
        )
    };
    assert_eq!(status, Status::Ok);
    assert!(slots.read_value::<usize>(1) > 0);
}

/// Calls the `signed_extrinsic_*_in_place_encode` export for `scheme` with `pointers` and `out_len`.
fn call_signed_extrinsic(scheme: Scheme, pointers: &[*mut u8; 4], out_len: usize) -> Status {
    let transaction = NonNull::new(pointers[0].cast());
    let output = MutSlice { ptr: pointers[2], len: out_len };
    let out_written = NonNull::new(pointers[3].cast());
    match scheme {
        Scheme::Ed25519 => {
            // SAFETY: non-null pointers address live aligned slots with full extents.
            unsafe {
                signing_transaction::bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    output,
                    out_written,
                )
            }
        }
        Scheme::Sr25519 => {
            // SAFETY: as above.
            unsafe {
                signing_transaction::bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    output,
                    out_written,
                )
            }
        }
        Scheme::Ecdsa => {
            // SAFETY: as above.
            unsafe {
                signing_transaction::bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    output,
                    out_written,
                )
            }
        }
    }
}

/// Checks all 13 census rows plus the reached-check disjoint control for one `signed_extrinsic`
/// scheme on `signing`.
#[track_caller]
fn check_signed_extrinsic(
    signing: &LiveSigning,
    scheme: Scheme,
    signature_bytes: &[u8],
    expected_control: Status,
) {
    let measured = signing.measurement();
    let expected_len = match scheme {
        Scheme::Ed25519 => measured.signed_extrinsic_ed25519,
        Scheme::Sr25519 => measured.signed_extrinsic_sr25519,
        Scheme::Ecdsa => measured.signed_extrinsic_ecdsa,
    };
    let stride = expected_len.max(256);
    assert!(stride <= slots::HEADROOM);
    let slots = Slots::new(3, stride);
    slots.put_bytes(0, signature_bytes);
    let defaults = [signing.workspace().start(), slots.ptr(0), slots.ptr(1), slots.ptr(2)];
    let before_slots = slots.snapshot();
    let before_signing = signing.workspace().snapshot();
    for null_arg in 0..4 {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        let status = call_signed_extrinsic(scheme, &pointers, expected_len);
        assert_eq!(status, Status::InvalidArgument, "{scheme:?} null {null_arg}");
        slots.assert_unchanged(&before_slots, "signed_extrinsic null");
        signing.workspace().assert_unchanged(&before_signing, "signed_extrinsic null");
    }
    for moved in SIGNED_MOVED {
        for peer in 0..4 {
            if moved == peer {
                continue;
            }
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            let expected =
                if moved == 0 { Status::InvalidArgument } else { Status::OverlappingRanges };
            let status = call_signed_extrinsic(scheme, &pointers, expected_len);
            assert_eq!(status, expected, "{scheme:?} overlap {moved} onto {peer}");
            slots.assert_unchanged(&before_slots, "signed_extrinsic overlap");
            signing.workspace().assert_unchanged(&before_signing, "signed_extrinsic overlap");
        }
    }
    assert_eq!(call_signed_extrinsic(scheme, &defaults, expected_len), expected_control);
    if expected_control == Status::Ok {
        assert_eq!(slots.read_value::<usize>(2), expected_len);
    }
}

#[test]
fn signing_transaction_exports_reject_null_and_overlapping_arguments() {
    let signer = Ed25519Signer::from_byte(0x22);
    let account = signer.account();
    let signing = check_init_and_open(&account);
    let reported: AccountId32 = check_two_arg_view(
        &signing,
        signing_transaction::bittensor_metal_subtensor_signing_transaction_account,
    );
    assert_eq!(reported.bytes, account.bytes);
    let _: CallPreimageCursor = check_two_arg_view(
        &signing,
        call_preimage::bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init,
    );
    let mortality: MortalityView = check_two_arg_view(
        &signing,
        signing_transaction::bittensor_metal_subtensor_signing_transaction_mortality_view,
    );
    assert_eq!(mortality.kind, 1);
    check_signing_message(&signing);
    let malformed_sr25519 = Sr25519Signature { bytes: [0x5A; 64] };
    check_signed_extrinsic(
        &signing,
        Scheme::Sr25519,
        &malformed_sr25519.bytes,
        Status::CryptoVerificationFailed,
    );
    let malformed_ecdsa = EcdsaSignature { bytes: [0x5A; 65] };
    check_signed_extrinsic(
        &signing,
        Scheme::Ecdsa,
        &malformed_ecdsa.bytes,
        Status::CryptoVerificationFailed,
    );
    let message = signing.signing_message();
    let ed25519_sig: Ed25519Signature = signer.sign(&message);
    check_signed_extrinsic(&signing, Scheme::Ed25519, &ed25519_sig.bytes, Status::Ok);
}
