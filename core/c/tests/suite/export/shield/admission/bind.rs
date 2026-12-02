//! Reached null and overlap checks for `bittensor_metal_shield_transaction_init` (27 remaining
//! census rows, plus all 4 previously zero-frame null checks on a live frame).

use core::ptr::{self, NonNull};

use c::crypto::account_ids::AccountId32;
use c::shield::{
    ShieldOuterTransactionInput, ShieldTransaction, ShieldTransactionMeasurement, bind,
};
use c::slice::{MutSlice, Scratch};
use c::status::Status;

use crate::export::shield::admission::{self, LiveShield, OuterFixture};
use crate::support;
use crate::support::live::LiveSigning;
use crate::support::slots::{self, Room, Slots};

/// Number of pointer-bearing parameters of `bittensor_metal_shield_transaction_init`.
const INIT_ARGS: usize = 6;

/// Parameter indices checked for overlaps in `shield_transaction_init`.
const INIT_MOVED: [usize; 5] = [0, 2, 3, 4, 5];

/// Live parameters for `bittensor_metal_shield_transaction_init`.
struct BindFixture {
    /// Available inner signing transaction handle.
    signing: LiveSigning,
    /// Retained outer inputs and node descriptors.
    outer: OuterFixture,
    /// Measured Shield workspace size.
    measured: ShieldTransactionMeasurement,
    /// Dedicated workspace backing with trailing headroom, initialized with [`MARKER`].
    workspace: Room,
    /// Four aligned slots for arguments `1, 2, 4, 5`.
    slots: Slots,
}

impl BindFixture {
    /// Prepares a live inner signing transaction, outer inputs, and aligned argument slots.
    fn new(account: &AccountId32) -> Self {
        let signing = admission::open_shield_inner(account);
        let outer = OuterFixture::recorded(account);
        let outer_input = outer.input();
        let mut measured = ShieldTransactionMeasurement { workspace: 0, final_extrinsic_max: 0 };
        let scratch = Slots::new(1, admission::SHIELD_SCRATCH);
        // SAFETY: measuring call with empty workspace and null `out_transaction` writes only
        // `measured`.
        let status = unsafe {
            bind::bittensor_metal_shield_transaction_init(
                signing.handle(),
                Some(NonNull::from(&outer_input)),
                Scratch { ptr: scratch.ptr(0), len: admission::SHIELD_SCRATCH },
                MutSlice { ptr: ptr::null_mut(), len: 0 },
                Some(NonNull::from(&mut measured)),
                None,
            )
        };
        assert_eq!(status, Status::InsufficientWorkspace);
        assert!(measured.workspace > 0 && measured.final_extrinsic_max > 0);
        let stride = admission::SHIELD_SCRATCH
            .max(measured.workspace)
            .max(size_of::<ShieldOuterTransactionInput>())
            .max(size_of::<ShieldTransactionMeasurement>());
        assert!(stride <= slots::HEADROOM);
        let workspace = Room::with_capacity(
            measured.workspace,
            measured.workspace.checked_add(slots::HEADROOM).unwrap(),
            support::MARKER,
        );
        let slots = Slots::new(4, stride);
        slots.put_value(0, outer_input);
        Self { signing, outer, measured, workspace, slots }
    }

    /// Invokes `bittensor_metal_shield_transaction_init` with `pointers[0..6]`.
    fn call(&self, pointers: &[*mut u8; INIT_ARGS]) -> Status {
        let inner = NonNull::new(pointers[0].cast());
        let outer = NonNull::new(pointers[1].cast());
        let scratch = Scratch { ptr: pointers[2], len: admission::SHIELD_SCRATCH };
        let workspace = MutSlice { ptr: pointers[3], len: self.measured.workspace };
        let out_measurement = NonNull::new(pointers[4].cast());
        let out_transaction = NonNull::new(pointers[5].cast());
        // SAFETY: every non-null pointer lies in `self.signing`, `self.workspace`, or `self.slots`
        // with room for its full extent, and overlapping arguments are rejected before any write.
        unsafe {
            bind::bittensor_metal_shield_transaction_init(
                inner,
                outer,
                scratch,
                workspace,
                out_measurement,
                out_transaction,
            )
        }
    }

    /// Returns the valid disjoint argument pointers `[0..6]`.
    fn defaults(&self) -> [*mut u8; INIT_ARGS] {
        [
            self.signing.workspace().start(),
            self.slots.ptr(0),
            self.slots.ptr(1),
            self.workspace.start(),
            self.slots.ptr(2),
            self.slots.ptr(3),
        ]
    }
}

/// Checks all 31 null and overlap cases for `shield_transaction_init` and returns the live
/// [`LiveShield`] opened by the disjoint `Status::Ok` control.
#[track_caller]
pub(crate) fn check_init_and_open(account: &AccountId32) -> LiveShield {
    let fixture = BindFixture::new(account);
    let defaults = fixture.defaults();
    let before_slots = fixture.slots.snapshot();
    let before_signing = fixture.signing.workspace().snapshot();
    let before_workspace = fixture.workspace.snapshot();
    for null_arg in 0..INIT_ARGS {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        assert_eq!(
            fixture.call(&pointers),
            Status::InvalidArgument,
            "shield_transaction_init null {null_arg}"
        );
        fixture.slots.assert_unchanged(&before_slots, "shield_transaction_init null");
        fixture.signing.workspace().assert_unchanged(&before_signing, "shield_transaction_init");
        fixture.workspace.assert_unchanged(&before_workspace, "shield_transaction_init null");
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
                "shield_transaction_init overlap {moved} onto {peer}"
            );
            fixture.slots.assert_unchanged(&before_slots, "shield_transaction_init overlap");
            fixture
                .signing
                .workspace()
                .assert_unchanged(&before_signing, "shield_transaction_init overlap");
            fixture
                .workspace
                .assert_unchanged(&before_workspace, "shield_transaction_init overlap");
        }
    }
    assert_eq!(fixture.call(&defaults), Status::Ok);
    assert_eq!(fixture.slots.read_value::<ShieldTransactionMeasurement>(2), fixture.measured);
    assert_eq!(
        fixture.slots.read_value::<Option<NonNull<ShieldTransaction>>>(3),
        fixture.workspace.handle()
    );
    LiveShield::from_initialized(
        fixture.signing,
        fixture.outer,
        fixture.measured,
        fixture.workspace,
    )
}
