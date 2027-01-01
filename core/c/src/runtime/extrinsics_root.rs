//! Zero-allocation Substrate `extrinsics_root` computation and verification exports.
//!
//! Link-isolated from extrinsic signing and GRANDPA verification.

use core::ptr::NonNull;

use bittensor_runtime::extrinsics_root::{self, Extrinsics, ExtrinsicsRootError, StateVersion};

use crate::admission;
use crate::crypto::ecdsa::H256;
use crate::metadata::storage;
use crate::range::{Extent, Separated};
use crate::slice::{Slice, SliceSlice, UnalignedElements};
use crate::status::Status;

/// `BT_RUNTIME_STATE_VERSION_V0`.
pub const STATE_VERSION_V0: u8 = 0;

/// `BT_RUNTIME_STATE_VERSION_V1`.
pub const STATE_VERSION_V1: u8 = 1;

/// Caller-lent slice of encoded extrinsics implementing [`Extrinsics`].
struct LentExtrinsics<'call> {
    /// Admitted slice descriptors.
    slices: &'call [Slice],
}

impl<'call> Extrinsics<'call> for LentExtrinsics<'call> {
    fn count(&self) -> usize {
        self.slices.len()
    }

    fn extrinsic(&self, index: usize) -> Option<&'call [u8]> {
        let &lent = self.slices.get(index)?;
        // SAFETY: the export admitted every element's extent and the caller lends its bytes.
        unsafe { admission::input(lent) }.ok()
    }
}

/// Computes Substrate's ordered `extrinsics_root` over `extrinsics` under `version` (`0` = V0,
/// `1` = V1) into `out_root`.
///
/// # Safety
///
/// `extrinsics` and every nested slice lend readable bytes; `out_root`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_extrinsics_root_compute(
    extrinsics: SliceSlice,
    version: u8,
    out_root: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compute(extrinsics, version, out_root) })
}

/// Verifies that `extrinsics` hash to `*expected_root` under `version` (`0` = V0, `1` = V1),
/// returning `BT_STATUS_OK` on match or `BT_STATUS_CRYPTO_VERIFICATION_FAILED` on mismatch.
///
/// # Safety
///
/// `expected_root`, when not null, is readable; `extrinsics` and every nested slice lend readable
/// bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_extrinsics_root_verify(
    expected_root: Option<NonNull<H256>>,
    extrinsics: SliceSlice,
    version: u8,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(expected_root, extrinsics, version) })
}

/// Parses a C `BtRuntimeStateVersion` byte.
const fn parse_version(version: u8) -> Result<StateVersion, Status> {
    match version {
        STATE_VERSION_V0 => Ok(StateVersion::V0),
        STATE_VERSION_V1 => Ok(StateVersion::V1),
        _ => Err(Status::InvalidArgument),
    }
}

/// Maps an [`ExtrinsicsRootError`] to a C API [`Status`].
const fn root_status(failure: ExtrinsicsRootError) -> Status {
    match failure {
        ExtrinsicsRootError::TooManyExtrinsics | ExtrinsicsRootError::MissingExtrinsic => {
            Status::InvalidArgument
        }
    }
}

/// [`bt_runtime_extrinsics_root_compute`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_extrinsics_root_compute`].
unsafe fn compute(
    extrinsics: SliceSlice,
    version: u8,
    out_root: Option<NonNull<H256>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(out_root)];
    let separated = admission::validate_writable(&writable)?;
    let mut separated =
        admission::check_borrowed_slices(&writable, &[extrinsics.extent()], separated)?;
    // SAFETY: `extrinsics` extent was checked above.
    let descriptors = unsafe { UnalignedElements::try_new(extrinsics.ptr, extrinsics.len) }
        .map_err(Status::extent)?;
    for item in descriptors {
        separated = admission::check_one_borrowed(&writable, item.extent(), separated)?;
    }
    let Separated { .. } = separated;
    let output = admission::admitted(out_root)?;
    let state_version = parse_version(version)?;
    // SAFETY: caller lends readable slice descriptors.
    let slices = unsafe { storage::slices_of(extrinsics) }?;
    for &item in slices {
        // SAFETY: validate every nested slice extent before computing.
        let _: &[u8] = unsafe { admission::input(item) }?;
    }
    let digest =
        extrinsics_root::compute(&LentExtrinsics { slices }, state_version).map_err(root_status)?;
    // SAFETY: `output` is admitted and separated from every input.
    unsafe { admission::put(output, H256 { bytes: digest }) };
    Ok(())
}

/// [`bt_runtime_extrinsics_root_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_extrinsics_root_verify`].
unsafe fn verify(
    expected_root: Option<NonNull<H256>>,
    extrinsics: SliceSlice,
    version: u8,
) -> Result<(), Status> {
    let expected_root = admission::admitted(expected_root)?;
    let state_version = parse_version(version)?;
    // SAFETY: caller lends readable slice descriptors.
    let slices = unsafe { storage::slices_of(extrinsics) }?;
    for &item in slices {
        // SAFETY: validate every nested slice extent before computing.
        let _: &[u8] = unsafe { admission::input(item) }?;
    }
    // SAFETY: `expected_root` is admitted with alignment 1.
    let H256 { bytes: expected } = unsafe { expected_root.as_ref() };
    let matched = extrinsics_root::verify(expected, &LentExtrinsics { slices }, state_version)
        .map_err(root_status)?;
    if matched { Ok(()) } else { Err(Status::CryptoVerificationFailed) }
}

#[cfg(test)]
mod tests {
    use core::mem;

    use super::*;

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn extrinsics_root_compute_verify_and_rejections() {
        let ext0 = [0x10_u8, 0x20, 0x30];
        let ext1 = [0xAA_u8; 40];
        let items = [
            Slice { ptr: ext0.as_ptr(), len: ext0.len() },
            Slice { ptr: ext1.as_ptr(), len: ext1.len() },
        ];
        let list = SliceSlice { ptr: items.as_ptr(), len: items.len() };

        let mut root_uninit = mem::MaybeUninit::<H256>::uninit();
        // SAFETY: disjoint buffers.
        let status = unsafe {
            bt_runtime_extrinsics_root_compute(
                list,
                STATE_VERSION_V1,
                NonNull::new(root_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(status, Status::Ok);
        // SAFETY: initialized on Ok.
        let root = unsafe { root_uninit.assume_init() };

        // SAFETY: valid root verifies.
        let ok_verify = unsafe {
            bt_runtime_extrinsics_root_verify(Some(NonNull::from(&root)), list, STATE_VERSION_V1)
        };
        assert_eq!(ok_verify, Status::Ok);

        // SAFETY: V0 differs when an extrinsic exceeds 32 bytes.
        let wrong_version = unsafe {
            bt_runtime_extrinsics_root_verify(Some(NonNull::from(&root)), list, STATE_VERSION_V0)
        };
        assert_eq!(wrong_version, Status::CryptoVerificationFailed);

        // SAFETY: invalid state version byte rejected.
        let bad_version =
            unsafe { bt_runtime_extrinsics_root_verify(Some(NonNull::from(&root)), list, 2) };
        assert_eq!(bad_version, Status::InvalidArgument);

        let mut overlap = [0_u8; 32];
        let overlap_items = [Slice { ptr: overlap.as_ptr(), len: overlap.len() }];
        // SAFETY: overlap between output and nested extrinsic is rejected before any write.
        let overlap_status = unsafe {
            bt_runtime_extrinsics_root_compute(
                SliceSlice { ptr: overlap_items.as_ptr(), len: 1 },
                STATE_VERSION_V1,
                NonNull::new(overlap.as_mut_ptr().cast()),
            )
        };
        assert_eq!(overlap_status, Status::OverlappingRanges);
    }
}
