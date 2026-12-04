//! The type `pallet_subtensor::staking::claim_root::RootClaimHotkeyWork`.

use runtime_interface::registry::pallet_subtensor::staking::claim_root::root_claim_hotkey_work::RootClaimHotkeyWork;

/// The C representation of an optional
/// `pallet_subtensor::staking::claim_root::RootClaimHotkeyWork`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalRootClaimHotkeyWork {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 3],
    /// The payload bytes, all zero for tag zero.
    pub value: RootClaimHotkeyWork,
}

const _: () = assert!(
    size_of::<OptionalRootClaimHotkeyWork>() == 16
        && align_of::<OptionalRootClaimHotkeyWork>() == 4,
    "the tag and its aligned payload"
);

impl From<Option<RootClaimHotkeyWork>> for OptionalRootClaimHotkeyWork {
    fn from(value: Option<RootClaimHotkeyWork>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, RootClaimHotkeyWork { rows: 0, queued: 0, new_rows: 0 }),
        };
        Self { kind, padding: [0; 3], value }
    }
}
