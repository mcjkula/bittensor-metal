//! The C layout of `BittensorMetalNodeSubtensorSpVersionRuntimeVersionView`.

use c::slice::Slice;
use runtime_interface::registry::sp_version::runtime_version::RuntimeVersion;

use crate::sequence::Cursor;

/// The layout of `BittensorMetalNodeSubtensorSpVersionRuntimeVersionView`.
#[repr(C)]
pub struct View {
    /// The C field `spec_name`.
    spec_name: Slice,
    /// The C field `impl_name`.
    impl_name: Slice,
    /// The C field `authoring_version`.
    authoring_version: u32,
    /// The C field `spec_version`.
    spec_version: u32,
    /// The C field `impl_version`.
    impl_version: u32,
    /// Initialized alignment bytes before the C field.
    before_apis: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The C field `apis`.
    apis: Cursor<135>,
    /// The C field `transaction_version`.
    transaction_version: u32,
    /// The C field `system_version`.
    system_version: u8,
    /// Initialized alignment bytes at the end of the C view.
    tail: [u8; 3],
}

const _: () = {
    assert!(
        size_of::<View>() == if size_of::<usize>() == 4 { 56 } else { 96 }
            && align_of::<View>() == if size_of::<usize>() == 4 { 4 } else { 8 },
        "the C view's size and alignment"
    );
    assert!(core::mem::offset_of!(View, spec_name) == 0, "the C offset of spec_name");
    assert!(
        core::mem::offset_of!(View, impl_name) == if size_of::<usize>() == 4 { 8 } else { 16 },
        "the C offset of impl_name"
    );
    assert!(
        core::mem::offset_of!(View, authoring_version)
            == if size_of::<usize>() == 4 { 16 } else { 32 },
        "the C offset of authoring_version"
    );
    assert!(
        core::mem::offset_of!(View, spec_version) == if size_of::<usize>() == 4 { 20 } else { 36 },
        "the C offset of spec_version"
    );
    assert!(
        core::mem::offset_of!(View, impl_version) == if size_of::<usize>() == 4 { 24 } else { 40 },
        "the C offset of impl_version"
    );
    assert!(
        core::mem::offset_of!(View, apis) == if size_of::<usize>() == 4 { 28 } else { 48 },
        "the C offset of apis"
    );
    assert!(
        core::mem::offset_of!(View, transaction_version)
            == if size_of::<usize>() == 4 { 48 } else { 88 },
        "the C offset of transaction_version"
    );
    assert!(
        core::mem::offset_of!(View, system_version)
            == if size_of::<usize>() == 4 { 52 } else { 92 },
        "the C offset of system_version"
    );
};

impl From<&RuntimeVersion<'_>> for View {
    fn from(value: &RuntimeVersion<'_>) -> Self {
        Self {
            spec_name: Slice { ptr: value.spec_name.as_ptr(), len: value.spec_name.len() },
            impl_name: Slice { ptr: value.impl_name.as_ptr(), len: value.impl_name.len() },
            authoring_version: value.authoring_version,
            spec_version: value.spec_version,
            impl_version: value.impl_version,
            before_apis: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            apis: {
                let (count, bytes) = value.apis.remaining();
                Cursor::start(count, Slice { ptr: bytes.as_ptr(), len: bytes.len() })
            },
            transaction_version: value.transaction_version,
            system_version: value.system_version,
            tail: [0; 3],
        }
    }
}
