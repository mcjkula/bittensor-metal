//! The C layout `BittensorMetalNodeSubtensorFrameSystemPhase`.

use runtime_interface::registry::frame_system::phase;

/// The frozen C carrier `BittensorMetalNodeSubtensorFrameSystemPhase`.
#[repr(C)]
pub struct Phase {
    /// The SCALE tag.
    pub kind: u8,
    /// The initialized alignment bytes.
    pub padding: [u8; 3],
    /// The payload in C field order, zero when inactive.
    pub value: [u32; 1],
}

const _: () = assert!(
    size_of::<Phase>() == 8 && align_of::<Phase>() == 4 && core::mem::offset_of!(Phase, value) == 4,
    "the C tag and aligned payload"
);

impl From<phase::Phase> for Phase {
    fn from(decoded: phase::Phase) -> Self {
        let (kind, value) = match decoded {
            phase::Phase::ApplyExtrinsic { value } => (0, [value]),
            phase::Phase::Finalization => (1, [0; 1]),
            phase::Phase::Initialization => (2, [0; 1]),
        };
        Self { kind, padding: [0; 3], value }
    }
}
