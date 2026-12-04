//! The C layout `BittensorMetalNodeSubtensorPalletGrandpaStored`.

use runtime_interface::registry::pallet_grandpa::stored;

/// The frozen C carrier `BittensorMetalNodeSubtensorPalletGrandpaStored`.
#[repr(C)]
pub struct Stored {
    /// The SCALE tag.
    pub kind: u8,
    /// The initialized alignment bytes.
    pub padding: [u8; 3],
    /// The payload in C field order, zero when inactive.
    pub value: [u32; 2],
}

const _: () = assert!(
    size_of::<Stored>() == 12
        && align_of::<Stored>() == 4
        && core::mem::offset_of!(Stored, value) == 4,
    "the C tag and aligned payload"
);

impl From<stored::Stored> for Stored {
    fn from(decoded: stored::Stored) -> Self {
        let (kind, value) = match decoded {
            stored::Stored::Live => (0, [0; 2]),
            stored::Stored::PendingPause { scheduled_at, delay } => (1, [scheduled_at, delay]),
            stored::Stored::Paused => (2, [0; 2]),
            stored::Stored::PendingResume { scheduled_at, delay } => (3, [scheduled_at, delay]),
        };
        Self { kind, padding: [0; 3], value }
    }
}
