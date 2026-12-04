//! The C layout of `BittensorMetalNodeSubtensorFrameSystemLastRuntimeUpgradeView`.

use c::slice::Slice;
use runtime_interface::registry::frame_system::last_runtime_upgrade::LastRuntimeUpgrade;

/// The layout of `BittensorMetalNodeSubtensorFrameSystemLastRuntimeUpgradeView`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The C field `spec_version`.
    spec_version: u32,
    /// Initialized alignment bytes before the C field.
    before_spec_name: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The C field `spec_name`.
    spec_name: Slice,
}

const _: () = {
    assert!(
        size_of::<View>() == if size_of::<usize>() == 4 { 12 } else { 24 }
            && align_of::<View>() == if size_of::<usize>() == 4 { 4 } else { 8 },
        "the C view's size and alignment"
    );
    assert!(core::mem::offset_of!(View, spec_version) == 0, "the C offset of spec_version");
    assert!(
        core::mem::offset_of!(View, spec_name) == if size_of::<usize>() == 4 { 4 } else { 8 },
        "the C offset of spec_name"
    );
};

impl From<&LastRuntimeUpgrade<'_>> for View {
    fn from(value: &LastRuntimeUpgrade<'_>) -> Self {
        Self {
            spec_version: value.spec_version,
            before_spec_name: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            spec_name: Slice { ptr: value.spec_name.as_ptr(), len: value.spec_name.len() },
        }
    }
}
