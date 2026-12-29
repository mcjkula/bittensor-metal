//! The argument a case passes for each parameter type of the header.

use core::ptr::NonNull;

use bittensor_c::crypto::account_ids::{AccountId32, AccountId32Slice};
use bittensor_c::crypto::ecdsa::H256;
use bittensor_c::evm::{H160, H160Slice, H256Slice, SizeSlice};
use bittensor_c::metadata::node::{CursorNode, CursorNodeMutSlice};
use bittensor_c::rpc::sequences::{H256MutSlice, StorageChange, StorageChangeMutSlice};
use bittensor_c::runtime::construction::{
    RuntimeTransactionExtension, RuntimeTransactionExtensionSlice,
};
use bittensor_c::scale::sequences;
use bittensor_c::slice::{MutSlice, Scratch, SizeMutSlice, Slice, SliceSlice};
use bittensor_c::timelock::weights::{UidMutSlice, UidSlice, WeightMutSlice, WeightSlice};
use bittensor_weights::{Uid, Weight};

use crate::support::{self, Parameter};

impl<T> Parameter for Option<NonNull<T>> {
    fn region() -> Option<usize> {
        Some(size_of::<T>())
    }

    fn argument(pointer: *mut u8) -> Self {
        NonNull::new(pointer.cast())
    }
}

impl<T> Parameter for *const T {
    fn region() -> Option<usize> {
        support::values::<T>()
    }

    fn argument(pointer: *mut u8) -> Self {
        pointer.cast_const().cast()
    }
}

impl<T> Parameter for *mut T {
    fn region() -> Option<usize> {
        support::values::<T>()
    }

    fn argument(pointer: *mut u8) -> Self {
        pointer.cast()
    }
}

impl Parameter for usize {
    fn region() -> Option<usize> {
        None
    }

    fn argument(_: *mut u8) -> Self {
        support::ELEMENTS
    }
}

/// Implements [`Parameter`] for each integer type that a case passes as zero.
///
/// `zero!(u8);` expands to:
///
/// ```text
/// impl Parameter for u8 {
///     fn region() -> Option<usize> {
///         None
///     }
///
///     fn argument(_: *mut u8) -> Self {
///         0
///     }
/// }
/// ```
macro_rules! zero {
    ($($integer:ty),+) => {
        $(
            impl Parameter for $integer {
                fn region() -> Option<usize> {
                    None
                }

                fn argument(_: *mut u8) -> Self {
                    0
                }
            }
        )+
    };
}

zero!(i8, i16, i32, i64, u8, u16, u32, u64);

impl Parameter for Slice {
    fn region() -> Option<usize> {
        support::lent::<u8>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<u8>() }
    }
}

impl Parameter for MutSlice {
    fn region() -> Option<usize> {
        support::lent::<u8>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<u8>() }
    }
}

impl Parameter for Scratch {
    fn region() -> Option<usize> {
        support::lent::<u8>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<u8>() }
    }
}

impl Parameter for SliceSlice {
    fn region() -> Option<usize> {
        support::lent::<Slice>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<Slice>() }
    }
}

impl Parameter for SizeSlice {
    fn region() -> Option<usize> {
        support::lent::<usize>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<usize>() }
    }
}

impl Parameter for SizeMutSlice {
    fn region() -> Option<usize> {
        support::lent::<usize>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<usize>() }
    }
}

macro_rules! sequence_slice_parameters {
    ($($slice:ty, $mut_slice:ty, $kind:ty;)*) => {$(
        impl Parameter for $slice {
            fn region() -> Option<usize> {
                support::lent::<$kind>()
            }

            fn argument(pointer: *mut u8) -> Self {
                Self { ptr: pointer.cast_const().cast(), len: support::elements::<$kind>() }
            }
        }

        impl Parameter for $mut_slice {
            fn region() -> Option<usize> {
                support::lent::<$kind>()
            }

            fn argument(pointer: *mut u8) -> Self {
                Self { ptr: pointer.cast(), len: support::elements::<$kind>() }
            }
        }
    )*};
}

sequence_slice_parameters! {
    sequences::BoolSlice, sequences::BoolMutSlice, u8;
    sequences::U16Slice, sequences::U16MutSlice, u16;
    sequences::U32Slice, sequences::U32MutSlice, u32;
    sequences::U64Slice, sequences::U64MutSlice, u64;
    sequences::U128Slice, sequences::U128MutSlice, bittensor_c::scale::U128;
    sequences::U256Slice, sequences::U256MutSlice, bittensor_c::scale::U256;
    sequences::I8Slice, sequences::I8MutSlice, i8;
    sequences::I16Slice, sequences::I16MutSlice, i16;
    sequences::I32Slice, sequences::I32MutSlice, i32;
    sequences::I64Slice, sequences::I64MutSlice, i64;
    sequences::I128Slice, sequences::I128MutSlice, bittensor_c::scale::I128;
    sequences::I256Slice, sequences::I256MutSlice, bittensor_c::scale::I256;
}

impl Parameter for H160Slice {
    fn region() -> Option<usize> {
        support::lent::<H160>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<H160>() }
    }
}

impl Parameter for H256Slice {
    fn region() -> Option<usize> {
        support::lent::<H256>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<H256>() }
    }
}

impl Parameter for AccountId32Slice {
    fn region() -> Option<usize> {
        support::lent::<AccountId32>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<AccountId32>() }
    }
}

impl Parameter for UidSlice {
    fn region() -> Option<usize> {
        support::lent::<Uid>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<Uid>() }
    }
}

impl Parameter for UidMutSlice {
    fn region() -> Option<usize> {
        support::lent::<Uid>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<Uid>() }
    }
}

impl Parameter for WeightSlice {
    fn region() -> Option<usize> {
        support::lent::<Weight>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast_const().cast(), len: support::elements::<Weight>() }
    }
}

impl Parameter for WeightMutSlice {
    fn region() -> Option<usize> {
        support::lent::<Weight>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<Weight>() }
    }
}

impl Parameter for CursorNodeMutSlice {
    fn region() -> Option<usize> {
        support::lent::<CursorNode>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<CursorNode>() }
    }
}

impl Parameter for RuntimeTransactionExtensionSlice {
    fn region() -> Option<usize> {
        support::lent::<RuntimeTransactionExtension>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self {
            ptr: pointer.cast_const().cast(),
            len: support::elements::<RuntimeTransactionExtension>(),
        }
    }
}

impl Parameter for H256MutSlice {
    fn region() -> Option<usize> {
        support::lent::<H256>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<H256>() }
    }
}

impl Parameter for StorageChangeMutSlice {
    fn region() -> Option<usize> {
        support::lent::<StorageChange>()
    }

    fn argument(pointer: *mut u8) -> Self {
        Self { ptr: pointer.cast(), len: support::elements::<StorageChange>() }
    }
}
