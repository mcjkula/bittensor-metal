//! The weights exports: the mechanism storage index, the commit hash and the derivation of a
//! weight row, with the mirrors of the header's subnet, constraint and `u16` carriers.

use core::ptr::NonNull;

use crypto::hash;
use subtensor::weights::{self, CommitHashError, DeriveError, StorageIndexError};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::range::{Extent, Separated};
use crate::scale::sequences::U16Slice;
use crate::slice::{self, Scratch};
use crate::status::Status;
use crate::timelock::weights::{UidMutSlice, UidSlice, WeightMutSlice, WeightSlice};

/// A subnet (`BittensorMetalNetUid`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct NetUid {
    /// The subnet's number.
    pub value: u16,
}

/// The storage key of one mechanism of one subnet (`BittensorMetalNetUidStorageIndex`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct NetUidStorageIndex {
    /// The index.
    pub value: u16,
}

/// The effective limits a weight row is derived under (`BittensorMetalWeightConstraint`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Constraint {
    /// The largest share of one weight, out of `u16::MAX`.
    pub max_weight_limit: u16,
    /// The fewest entries a row holds.
    pub min_allowed_weights: u16,
}

const _: () = assert!(
    align_of::<u16>() == size_of::<u16>()
        && size_of::<NetUid>() == size_of::<u16>()
        && align_of::<NetUid>() == align_of::<u16>()
        && size_of::<NetUidStorageIndex>() == size_of::<u16>()
        && align_of::<NetUidStorageIndex>() == align_of::<u16>()
        && size_of::<Constraint>() == 2 * size_of::<u16>()
        && align_of::<Constraint>() == align_of::<u16>()
        && size_of::<U16Slice>() == 2 * size_of::<usize>()
        && align_of::<U16Slice>() == align_of::<usize>(),
    "subnet, constraint and u16 slice layouts"
);

/// Returns the scratch size in bytes [`bittensor_metal_subtensor_weights_derive`] requires.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_subtensor_weights_derive_scratch_len() -> usize {
    weights::DERIVE_SCRATCH_BYTES
}

/// The inputs of one commit hash, as the export receives them.
#[derive(Clone, Copy)]
struct Commit {
    /// The hotkey.
    hotkey: Option<NonNull<AccountId32>>,
    /// The mechanism storage index.
    index: Option<NonNull<NetUidStorageIndex>>,
    /// The uids.
    uids: UidSlice,
    /// The weights.
    values: WeightSlice,
    /// The salt.
    salt: U16Slice,
    /// The version key.
    version_key: u64,
}

/// The inputs of one derivation, as the export receives them.
#[derive(Clone, Copy)]
struct Row {
    /// The uids.
    uids: UidSlice,
    /// The weights.
    values: WeightSlice,
    /// The limits.
    constraint: Option<NonNull<Constraint>>,
    /// The bitmap of the uids.
    scratch: Scratch,
}

/// Writes the storage index of mechanism `mecid` of subnet `netuid` to `out_index`.
///
/// # Safety
///
/// `netuid`, when not null, is valid for a read; `out_index`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_mechanism_storage_index_encode(
    netuid: Option<NonNull<NetUid>>,
    mecid: u8,
    out_index: Option<NonNull<NetUidStorageIndex>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { storage_index_encode(netuid, mecid, out_index) })
}

/// [`bittensor_metal_subtensor_mechanism_storage_index_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_mechanism_storage_index_encode`].
unsafe fn storage_index_encode(
    netuid: Option<NonNull<NetUid>>,
    mecid: u8,
    out_index: Option<NonNull<NetUidStorageIndex>>,
) -> Result<(), Status> {
    let netuid = slice::aligned(netuid).map_err(Status::pointer)?;
    let output = slice::aligned(out_index).map_err(Status::pointer)?;
    // The two admitted carriers each occupy one aligned u16.
    if netuid.addr() == output.addr() {
        return Err(Status::OverlappingRanges);
    }
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read; nothing
    // writes it during the call.
    let NetUid { value } = unsafe { netuid.read() };
    let index = weights::mechanism_storage_index(weights::NetUid::new(value), mecid)
        .map_err(storage_index_status)?;
    // SAFETY: the pointer is admitted, separated from the input, and the caller guarantees it is
    // valid for a write.
    unsafe { admission::put(output, NetUidStorageIndex { value: index.get() }) };
    Ok(())
}

/// The status of a subnet and mechanism without a storage index.
const fn storage_index_status(failure: StorageIndexError) -> Status {
    match failure {
        StorageIndexError::InvalidMechanism => Status::SubtensorInvalidMechanism,
        StorageIndexError::InvalidNetUid => Status::SubtensorInvalidNetuid,
    }
}

/// Writes the subnet and the mechanism that `index` stores to `out_netuid` and `out_mecid`.
///
/// # Safety
///
/// `index`, when not null, is valid for a read; `out_netuid` and `out_mecid`, when not null, are
/// valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_mechanism_storage_index_decode(
    index: Option<NonNull<NetUidStorageIndex>>,
    out_netuid: Option<NonNull<NetUid>>,
    out_mecid: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { storage_index_decode(index, out_netuid, out_mecid) })
}

/// [`bittensor_metal_subtensor_mechanism_storage_index_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_mechanism_storage_index_decode`].
unsafe fn storage_index_decode(
    index: Option<NonNull<NetUidStorageIndex>>,
    out_netuid: Option<NonNull<NetUid>>,
    out_mecid: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let index = slice::aligned(index).map_err(Status::pointer)?;
    let netuid = slice::aligned(out_netuid).map_err(Status::pointer)?;
    let mecid = admission::admitted(out_mecid)?;
    let index_address = index.addr().get();
    let net = netuid.addr().get();
    let mec = mecid.addr().get();
    if net == index_address
        || mec.wrapping_sub(net) < size_of::<NetUid>()
        || mec.wrapping_sub(index_address) < size_of::<NetUidStorageIndex>()
    {
        return Err(Status::OverlappingRanges);
    }
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read; nothing
    // writes it during the call.
    let NetUidStorageIndex { value } = unsafe { index.read() };
    let (subnet, mechanism) =
        weights::split_mechanism_storage_index(weights::NetUidStorageIndex::new(value));
    // SAFETY: the pointers are admitted, separated from each other and from the input, and the
    // caller guarantees they are valid for a write.
    unsafe { admission::put(netuid, NetUid { value: subnet.get() }) };
    // SAFETY: as above.
    unsafe { admission::put(mecid, mechanism) };
    Ok(())
}

/// Writes the commit-reveal hash of the weight row of `uids` and `values` under `hotkey`, `index`,
/// `salt` and `version_key` to `out_commit_hash`.
///
/// # Safety
///
/// `hotkey` and `index`, when not null, are valid for a read; `uids`, `values` and `salt` describe
/// readable caller memory; `out_commit_hash`, when not null, is valid for a write of 32 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_weights_commit_hash(
    hotkey: Option<NonNull<AccountId32>>,
    index: Option<NonNull<NetUidStorageIndex>>,
    uids: UidSlice,
    values: WeightSlice,
    salt: U16Slice,
    version_key: u64,
    output_commit_hash: Option<NonNull<[u8; hash::BLAKE2_256_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        commit_hash(&Commit { hotkey, index, uids, values, salt, version_key }, output_commit_hash)
    })
}

/// [`bittensor_metal_subtensor_weights_commit_hash`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_weights_commit_hash`].
unsafe fn commit_hash(
    call: &Commit,
    out_commit_hash: Option<NonNull<[u8; hash::BLAKE2_256_BYTES]>>,
) -> Result<(), Status> {
    let Commit { hotkey, index, uids, values, salt, version_key } = *call;
    let hotkey = admission::admitted(hotkey)?;
    let index = slice::aligned(index).map_err(Status::pointer)?;
    if [uids.len, values.len, salt.len].into_iter().any(|len| u32::try_from(len).is_err()) {
        return Err(Status::InvalidArgument);
    }
    admission::admitted_elements(uids.ptr, uids.len)?;
    admission::admitted_elements(values.ptr, values.len)?;
    admission::admitted_elements(salt.ptr, salt.len)?;
    let output = admission::admitted(out_commit_hash)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [
            Extent::pointee(Some(hotkey)),
            Extent::pointee(Some(index)),
            Extent::elements(uids.ptr, uids.len),
            Extent::elements(values.ptr, values.len),
            Extent::elements(salt.ptr, salt.len),
        ],
    )?;
    // SAFETY: the uids are admitted, and the caller guarantees they are readable for the call.
    let uids = unsafe { admission::admitted_slice(uids.ptr, uids.len) }?;
    // SAFETY: as above, for the weights.
    let values = unsafe { admission::admitted_slice(values.ptr, values.len) }?;
    // SAFETY: as above, for the salt.
    let salt = unsafe { admission::admitted_slice(salt.ptr, salt.len) }?;
    // SAFETY: the pointer is admitted, the carrier needs no alignment, and the caller guarantees
    // the read; nothing writes it during the call.
    let AccountId32 { bytes: key } = unsafe { hotkey.as_ref() };
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read.
    let NetUidStorageIndex { value } = unsafe { index.read() };
    let storage_index = weights::NetUidStorageIndex::new(value);
    let hash = weights::commit_hash(key, storage_index, uids, values, salt, version_key)
        .map_err(commit_hash_status)?;
    // SAFETY: the pointer is admitted, separated from every input, and the caller guarantees it is
    // valid for a write.
    unsafe { admission::put(output, hash) };
    Ok(())
}

/// The status of a weight row without a commit hash.
const fn commit_hash_status(failure: CommitHashError) -> Status {
    match failure {
        CommitHashError::CountMismatch => Status::SubtensorWeightVecNotEqualSize,
        CommitHashError::TooLong => Status::InvalidArgument,
    }
}

/// Clips and quantizes the weight row of `uids` and `values` under `constraint`.
///
/// The row goes to the fronts of `out_uids` and `out_values` and its length to `out_count`; on a
/// short output only `out_count` changes, to the length of the row. `scratch` holds
/// `bittensor_metal_subtensor_weights_derive_scratch_len()` bytes.
///
/// # Safety
///
/// `uids` and `values` describe readable caller memory; `constraint`, when not null, is valid for
/// a read; `scratch`, `out_uids` and `out_values` describe writable caller memory; `out_count`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_weights_derive(
    uids: UidSlice,
    values: WeightSlice,
    constraint: Option<NonNull<Constraint>>,
    scratch: Scratch,
    output_uids: UidMutSlice,
    output_values: WeightMutSlice,
    output_count: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        derive(&Row { uids, values, constraint, scratch }, output_uids, output_values, output_count)
    })
}

/// [`bittensor_metal_subtensor_weights_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_weights_derive`].
unsafe fn derive(
    row: &Row,
    out_uids: UidMutSlice,
    out_values: WeightMutSlice,
    count: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let Row { uids, values, constraint, scratch } = *row;
    let constraint = slice::aligned(constraint).map_err(Status::pointer)?;
    if u32::try_from(uids.len).is_err() || u32::try_from(values.len).is_err() {
        return Err(Status::InvalidArgument);
    }
    admission::admitted_elements(uids.ptr, uids.len)?;
    admission::admitted_elements(values.ptr, values.len)?;
    let bitmap = scratch.admit::<{ weights::DERIVE_SCRATCH_BYTES }>(1)?;
    admission::admitted_elements(out_uids.ptr.cast_const(), out_uids.len)?;
    admission::admitted_elements(out_values.ptr.cast_const(), out_values.len)?;
    let count = admission::admitted(count)?;
    let separated = admission::separate(
        [
            scratch.extent(),
            Extent::elements(out_uids.ptr.cast_const(), out_uids.len),
            Extent::elements(out_values.ptr.cast_const(), out_values.len),
            Extent::pointee(Some(count)),
        ],
        [
            Extent::elements(uids.ptr, uids.len),
            Extent::elements(values.ptr, values.len),
            Extent::pointee(Some(constraint)),
        ],
    )?;
    // SAFETY: the uids are admitted, and the caller guarantees they are readable for the call.
    let uids = unsafe { admission::admitted_slice(uids.ptr, uids.len) }?;
    // SAFETY: as above, for the weights.
    let values = unsafe { admission::admitted_slice(values.ptr, values.len) }?;
    // SAFETY: the scratch is admitted, separated from every other buffer, and the caller lends it
    // exclusively as working memory.
    unsafe { bitmap.as_ptr().write_bytes(0, 1) };
    // SAFETY: the scratch is now initialized and exclusively lent for the call.
    let bitmap = unsafe { &mut *bitmap.as_ptr() };
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees the read.
    let Constraint { max_weight_limit, min_allowed_weights } = unsafe { constraint.read() };
    let limits = weights::Constraint { max_weight_limit, min_allowed_weights };
    let preflight = weights::derive(uids, values, limits, bitmap, &mut [], &mut []);
    match preflight {
        Ok(()) => {
            // SAFETY: the pointer is admitted, separated from every other buffer, and the caller
            // guarantees it is valid for a write.
            unsafe { admission::put(count, uids.len()) };
            return Ok(());
        }
        Err(DeriveError::OutputTooSmall) => {}
        Err(
            failure @ (DeriveError::CountMismatch
            | DeriveError::TooLong
            | DeriveError::DuplicateUid
            | DeriveError::TooShort
            | DeriveError::LimitTooSmall),
        ) => return Err(derive_status(failure)),
    }
    if out_uids.len < uids.len() || out_values.len < values.len() {
        // SAFETY: the pointer is admitted, separated from every other buffer, and the caller
        // guarantees it is valid for a write.
        unsafe { admission::put(count, uids.len()) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the slots are admitted and separated, the caller guarantees they are writable, and
    // zero is a valid `Uid`.
    let out_uids =
        unsafe { admission::zeroed_mut_slice(out_uids.ptr, out_uids.len, uids.len(), separated) }?;
    // SAFETY: as above, for `Weight`.
    let out_values = unsafe {
        admission::zeroed_mut_slice(out_values.ptr, out_values.len, values.len(), separated)
    }?;
    weights::derive(uids, values, limits, bitmap, out_uids, out_values).map_err(derive_status)?;
    // SAFETY: the pointer is admitted, separated from every other buffer, and the caller
    // guarantees it is valid for a write.
    unsafe { admission::put(count, uids.len()) };
    Ok(())
}

/// The status of a weight row that is not derived.
const fn derive_status(failure: DeriveError) -> Status {
    match failure {
        DeriveError::CountMismatch => Status::SubtensorWeightVecNotEqualSize,
        DeriveError::TooLong => Status::InvalidArgument,
        DeriveError::DuplicateUid => Status::SubtensorDuplicateUids,
        DeriveError::TooShort => Status::SubtensorWeightVecLengthIsLow,
        DeriveError::LimitTooSmall => Status::SubtensorMaxWeightExceeded,
        DeriveError::OutputTooSmall => Status::OutputTooSmall,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::{array, ptr};

    use vectors::foreign;
    use vectors::table::{self, Cell};
    use weight_types::{Uid, Weight};

    use super::*;

    #[cfg(target_pointer_width = "64")]
    mod mapped;
    #[cfg(target_pointer_width = "64")]
    mod wide;

    const MARKER: u8 = 0xA5;
    const MARKER_WORD: u16 = 0xA5A5;
    const UNTOUCHED: usize = 0xA5;
    const VERSION_KEY: u64 = 0x0102_0304_0506_0708;
    /// The constraint under which every row of distinct uids derives.
    const OPEN: Constraint = Constraint { max_weight_limit: 65_535, min_allowed_weights: 0 };
    /// The six ranges of the overlap test: scratch, uid and weight outputs, count, uids and
    /// weights, eight bytes apart past the scratch.
    const STARTS: [usize; 6] = [
        0,
        weights::DERIVE_SCRATCH_BYTES,
        weights::DERIVE_SCRATCH_BYTES + 8,
        weights::DERIVE_SCRATCH_BYTES + 16,
        weights::DERIVE_SCRATCH_BYTES + 24,
        weights::DERIVE_SCRATCH_BYTES + 32,
    ];
    /// Writable ranges of [`STARTS`], which come first.
    const WRITABLE: usize = 4;

    /// The carriers of one commit hash, all lent from the test.
    struct Hashed {
        hotkey: AccountId32,
        index: NetUidStorageIndex,
        uids: Vec<Uid>,
        values: Vec<Weight>,
        salt: Vec<u16>,
    }

    /// One derivation's carriers, any of which may point anywhere.
    #[derive(Clone, Copy)]
    struct Carriers {
        uids: UidSlice,
        values: WeightSlice,
        constraint: *const Constraint,
        scratch: Scratch,
        out_uids: UidMutSlice,
        out_values: WeightMutSlice,
        count: *mut usize,
    }

    impl Hashed {
        fn from_row(row: &table::Row) -> Self {
            let index = u16::try_from(integer(field(row, "netuid"))).expect("the netuid is a u16");
            Self {
                hotkey: AccountId32 {
                    bytes: field(row, "account").parse_bytes().expect("32 bytes"),
                },
                index: NetUidStorageIndex { value: index },
                uids: words(row, "uids").into_iter().map(|value| Uid { value }).collect(),
                values: words(row, "values").into_iter().map(|value| Weight { value }).collect(),
                salt: words(row, "salt"),
            }
        }

        fn hash(&self, version_key: u64, output: &mut [u8; hash::BLAKE2_256_BYTES]) -> Status {
            // SAFETY: every carrier describes memory the test owns.
            unsafe {
                bittensor_metal_subtensor_weights_commit_hash(
                    Some(NonNull::from(&self.hotkey)),
                    Some(NonNull::from(&self.index)),
                    UidSlice { ptr: self.uids.as_ptr(), len: self.uids.len() },
                    WeightSlice { ptr: self.values.as_ptr(), len: self.values.len() },
                    U16Slice { ptr: self.salt.as_ptr(), len: self.salt.len() },
                    version_key,
                    Some(NonNull::from(output)),
                )
            }
        }
    }

    impl Carriers {
        /// # Safety
        ///
        /// Every carrier is valid for the export or null, and the test chooses the overlaps.
        unsafe fn derive(self) -> Status {
            // SAFETY: as the caller guarantees.
            unsafe {
                bittensor_metal_subtensor_weights_derive(
                    self.uids,
                    self.values,
                    NonNull::new(self.constraint.cast_mut()),
                    self.scratch,
                    self.out_uids,
                    self.out_values,
                    NonNull::new(self.count),
                )
            }
        }
    }

    fn field(row: &table::Row, name: &str) -> Cell {
        row.get(name).expect("the row has the field")
    }

    fn integer(cell: Cell) -> u128 {
        cell.parse_unsigned().expect("the cell is an integer")
    }

    fn words(row: &table::Row, name: &str) -> Vec<u16> {
        let items = field(row, name).items();
        items.map(|item| u16::try_from(integer(item)).expect("the item is a u16")).collect()
    }

    fn uid_slice(uids: &[Uid]) -> UidSlice {
        UidSlice { ptr: uids.as_ptr(), len: uids.len() }
    }

    fn weight_slice(values: &[Weight]) -> WeightSlice {
        WeightSlice { ptr: values.as_ptr(), len: values.len() }
    }

    fn sequential() -> Hashed {
        Hashed {
            hotkey: AccountId32 { bytes: array::from_fn(|index| u8::try_from(index).unwrap()) },
            index: NetUidStorageIndex { value: 4138 },
            uids: alloc::vec![Uid { value: 1 }, Uid { value: 257 }, Uid { value: 65_535 }],
            values: alloc::vec![
                Weight { value: 0 },
                Weight { value: 32_768 },
                Weight { value: 65_535 }
            ],
            salt: alloc::vec![2, 258, 65_534],
        }
    }

    fn encode(netuid: NetUid, mecid: u8, index: &mut NetUidStorageIndex) -> Status {
        // SAFETY: both carriers are valid and distinct.
        unsafe {
            bittensor_metal_subtensor_mechanism_storage_index_encode(
                Some(NonNull::from(&netuid)),
                mecid,
                Some(NonNull::from(index)),
            )
        }
    }

    #[test]
    fn the_foreign_commit_hashes_hash_through_the_export() {
        let mut rows = 0_usize;
        for row in foreign::WEIGHTS_COMMIT_HASH.rows() {
            let carriers = Hashed::from_row(&row);
            let version_key = u64::try_from(integer(field(&row, "version_key"))).unwrap();
            let expected: [u8; 32] = field(&row, "hash").parse_bytes().expect("32 bytes");
            let mut output = [MARKER; hash::BLAKE2_256_BYTES];
            assert_eq!(carriers.hash(version_key, &mut output), Status::Ok);
            assert_eq!(output, expected);
            rows += 1;
        }
        assert_eq!(rows, 3);
        let expected = [
            0x36, 0xD6, 0xE7, 0x1C, 0x2E, 0x6D, 0xF8, 0xD0, 0xB6, 0x63, 0xAE, 0x70, 0x3E, 0x1B,
            0xF9, 0x4F, 0x0E, 0x56, 0x80, 0x8F, 0xA1, 0x57, 0x2B, 0x59, 0x39, 0x77, 0xAF, 0x04,
            0x7D, 0x5D, 0x6F, 0xBE,
        ];
        let mut output = [MARKER; hash::BLAKE2_256_BYTES];
        assert_eq!(sequential().hash(VERSION_KEY, &mut output), Status::Ok);
        assert_eq!(output, expected);
    }

    #[test]
    fn the_commit_hash_rejects_invalid_carriers_without_writing() {
        let mut uneven = sequential();
        let _: Option<Weight> = uneven.values.pop();
        let mut output = [MARKER; hash::BLAKE2_256_BYTES];
        assert_eq!(uneven.hash(VERSION_KEY, &mut output), Status::SubtensorWeightVecNotEqualSize);
        assert_eq!(output, [MARKER; hash::BLAKE2_256_BYTES]);
        let mut overlapping = sequential().hotkey;
        let before = overlapping;
        let index = NetUidStorageIndex { value: 42 };
        // SAFETY: the hotkey and the output are the same 32 bytes, which the export refuses
        // before it writes.
        let status = unsafe {
            bittensor_metal_subtensor_weights_commit_hash(
                Some(NonNull::from(&overlapping)),
                Some(NonNull::from(&index)),
                UidSlice { ptr: ptr::null(), len: 0 },
                WeightSlice { ptr: ptr::null(), len: 0 },
                U16Slice { ptr: ptr::null(), len: 0 },
                VERSION_KEY,
                Some(NonNull::from(&mut overlapping.bytes)),
            )
        };
        assert_eq!(status, Status::OverlappingRanges);
        assert_eq!(overlapping, before);
    }

    #[test]
    fn derivation_reports_a_misaligned_carrier_at_every_position() {
        let uids = [Uid { value: 1 }];
        let values = [Weight { value: 1 }];
        let mut backing = [MARKER_WORD; 2];
        let odd = backing.as_mut_ptr().wrapping_byte_add(1);
        let mut scratch = [MARKER; weights::DERIVE_SCRATCH_BYTES];
        let mut out_uids = [Uid { value: MARKER_WORD }];
        let mut out_values = [Weight { value: MARKER_WORD }];
        let mut count = UNTOUCHED;
        for position in 0_usize..4 {
            let carriers = Carriers {
                uids: if position == 0 {
                    UidSlice { ptr: odd.cast_const().cast(), len: 1 }
                } else {
                    uid_slice(&uids)
                },
                values: if position == 1 {
                    WeightSlice { ptr: odd.cast_const().cast(), len: 1 }
                } else {
                    weight_slice(&values)
                },
                constraint: ptr::from_ref(&OPEN),
                scratch: Scratch { ptr: scratch.as_mut_ptr(), len: weights::DERIVE_SCRATCH_BYTES },
                out_uids: UidMutSlice {
                    ptr: if position == 2 { odd.cast() } else { out_uids.as_mut_ptr() },
                    len: 1,
                },
                out_values: WeightMutSlice {
                    ptr: if position == 3 { odd.cast() } else { out_values.as_mut_ptr() },
                    len: 1,
                },
                count: &raw mut count,
            };
            // SAFETY: every carrier is valid but for the misaligned one, which the export refuses
            // before it reads or writes.
            assert_eq!(unsafe { carriers.derive() }, Status::MisalignedBuffer);
            assert_eq!(count, UNTOUCHED);
            assert_eq!((out_uids[0].value, out_values[0].value), (MARKER_WORD, MARKER_WORD));
            assert_eq!(backing, [MARKER_WORD; 2]);
            assert_eq!(scratch, [MARKER; weights::DERIVE_SCRATCH_BYTES]);
        }
        let constraints = [OPEN; 2];
        let carriers = Carriers {
            uids: uid_slice(&uids),
            values: weight_slice(&values),
            constraint: constraints.as_ptr().wrapping_byte_add(1),
            scratch: Scratch { ptr: scratch.as_mut_ptr(), len: weights::DERIVE_SCRATCH_BYTES },
            out_uids: UidMutSlice { ptr: out_uids.as_mut_ptr(), len: 1 },
            out_values: WeightMutSlice { ptr: out_values.as_mut_ptr(), len: 1 },
            count: &raw mut count,
        };
        // SAFETY: as above.
        assert_eq!(unsafe { carriers.derive() }, Status::MisalignedBuffer);
        assert_eq!(count, UNTOUCHED);
    }

    #[test]
    fn derivation_publishes_the_row_length_only_for_a_short_output() {
        let uids = [Uid { value: 1 }, Uid { value: 2 }, Uid { value: 65_535 }];
        let mixed = [Weight { value: 9 }, Weight { value: 0 }, Weight { value: 0 }];
        let full_row = Constraint { max_weight_limit: 65_535, min_allowed_weights: 2 };
        let mut raw = [MARKER; weights::DERIVE_SCRATCH_BYTES + 2];
        let base = raw.as_mut_ptr();
        let scratch = Scratch { ptr: base.wrapping_add(1), len: weights::DERIVE_SCRATCH_BYTES };
        let mut out_uids = [Uid { value: MARKER_WORD }; 3];
        let mut out_values = [Weight { value: MARKER_WORD }; 3];
        let mut count = UNTOUCHED;
        let short = Carriers {
            uids: uid_slice(&uids),
            values: weight_slice(&mixed),
            constraint: &raw const full_row,
            scratch,
            out_uids: UidMutSlice { ptr: out_uids.as_mut_ptr(), len: 2 },
            out_values: WeightMutSlice { ptr: out_values.as_mut_ptr(), len: 3 },
            count: &raw mut count,
        };
        // SAFETY: every carrier is valid and distinct.
        assert_eq!(unsafe { short.derive() }, Status::OutputTooSmall);
        assert_eq!(count, 3);
        assert_eq!(out_uids, [Uid { value: MARKER_WORD }; 3]);
        count = UNTOUCHED;
        let short_scratch = Carriers {
            uids: uid_slice(&uids),
            values: weight_slice(&mixed),
            constraint: &raw const full_row,
            scratch: Scratch { ptr: base, len: weights::DERIVE_SCRATCH_BYTES - 1 },
            out_uids: UidMutSlice { ptr: out_uids.as_mut_ptr(), len: 3 },
            out_values: WeightMutSlice { ptr: out_values.as_mut_ptr(), len: 3 },
            count: &raw mut count,
        };
        // SAFETY: as above.
        assert_eq!(unsafe { short_scratch.derive() }, Status::InsufficientScratch);
        assert_eq!(count, UNTOUCHED);
        let whole = Carriers {
            uids: uid_slice(&uids),
            values: weight_slice(&mixed),
            constraint: &raw const full_row,
            scratch,
            out_uids: UidMutSlice { ptr: out_uids.as_mut_ptr(), len: 3 },
            out_values: WeightMutSlice { ptr: out_values.as_mut_ptr(), len: 3 },
            count: &raw mut count,
        };
        // SAFETY: as above.
        assert_eq!(unsafe { whole.derive() }, Status::Ok);
        assert_eq!(count, 3);
        assert_eq!(out_uids, uids);
        assert_eq!(
            out_values,
            [Weight { value: 65_535 }, Weight { value: 0 }, Weight { value: 0 }]
        );
        assert_eq!((raw[0], raw[weights::DERIVE_SCRATCH_BYTES + 1]), (MARKER, MARKER));
        count = UNTOUCHED;
        let closed = Constraint { max_weight_limit: 0, min_allowed_weights: 0 };
        let empty = Carriers {
            uids: UidSlice { ptr: ptr::null(), len: 0 },
            values: WeightSlice { ptr: ptr::null(), len: 0 },
            constraint: &raw const closed,
            scratch,
            out_uids: UidMutSlice { ptr: ptr::null_mut(), len: 0 },
            out_values: WeightMutSlice { ptr: ptr::null_mut(), len: 0 },
            count: &raw mut count,
        };
        // SAFETY: as above.
        assert_eq!(unsafe { empty.derive() }, Status::Ok);
        assert_eq!(count, 0);
    }

    /// Tests the six ranges of a derivation with each pair overlapping in turn.
    #[test]
    fn derivation_rejects_every_overlap_of_two_ranges_before_writing() {
        for left in 0..WRITABLE {
            for right in left + 1..STARTS.len() {
                let mut raw = alloc::vec![u64::from_le_bytes([MARKER; 8]); weights::DERIVE_SCRATCH_BYTES / 8 + 6];
                let base = raw.as_mut_ptr().cast::<u8>();
                let mut starts = STARTS;
                starts[right] = starts[left];
                let [scratch, out_uids, out_values, count, uids, values] =
                    starts.map(|start| base.wrapping_add(start));
                let carriers = Carriers {
                    uids: UidSlice { ptr: uids.cast_const().cast(), len: 4 },
                    values: WeightSlice { ptr: values.cast_const().cast(), len: 4 },
                    constraint: ptr::from_ref(&OPEN),
                    scratch: Scratch { ptr: scratch, len: weights::DERIVE_SCRATCH_BYTES },
                    out_uids: UidMutSlice { ptr: out_uids.cast(), len: 4 },
                    out_values: WeightMutSlice { ptr: out_values.cast(), len: 4 },
                    count: count.cast(),
                };
                let before = raw.clone();
                // SAFETY: every carrier lies inside `raw`; the export refuses the overlap before
                // it reads or writes.
                assert_eq!(unsafe { carriers.derive() }, Status::OverlappingRanges);
                assert_eq!(raw, before, "ranges {left} and {right}");
            }
        }
    }

    #[test]
    fn the_storage_index_round_trips_and_failures_write_nothing() {
        let netuid = NetUid { value: 42 };
        let mut index = NetUidStorageIndex { value: MARKER_WORD };
        assert_eq!(encode(netuid, 1, &mut index), Status::Ok);
        assert_eq!(index.value, 4138);
        let mut returned = NetUid { value: MARKER_WORD };
        let mut mecid = MARKER;
        // SAFETY: every carrier is valid and distinct.
        let decoded = unsafe {
            bittensor_metal_subtensor_mechanism_storage_index_decode(
                Some(NonNull::from(&index)),
                Some(NonNull::from(&mut returned)),
                Some(NonNull::from(&mut mecid)),
            )
        };
        assert_eq!((decoded, returned.value, mecid), (Status::Ok, 42, 1));
        index.value = MARKER_WORD;
        assert_eq!(encode(netuid, 16, &mut index), Status::SubtensorInvalidMechanism);
        assert_eq!(encode(NetUid { value: 4096 }, 0, &mut index), Status::SubtensorInvalidNetuid);
        assert_eq!(index.value, MARKER_WORD);
        let subnets = [netuid; 2];
        // SAFETY: the misaligned subnet is refused before it is read.
        let misaligned = unsafe {
            bittensor_metal_subtensor_mechanism_storage_index_encode(
                NonNull::new(subnets.as_ptr().wrapping_byte_add(1).cast_mut()),
                0,
                Some(NonNull::from(&mut index)),
            )
        };
        assert_eq!(misaligned, Status::MisalignedBuffer);
        // SAFETY: the null output is refused before anything is read.
        let null = unsafe {
            bittensor_metal_subtensor_mechanism_storage_index_encode(
                Some(NonNull::from(&netuid)),
                0,
                None,
            )
        };
        assert_eq!(null, Status::InvalidArgument);
        // SAFETY: the subnet output overlaps the index, which the export refuses before writing.
        let overlapping = unsafe {
            bittensor_metal_subtensor_mechanism_storage_index_decode(
                Some(NonNull::from(&index)),
                Some(NonNull::from(&mut index).cast()),
                Some(NonNull::from(&mut mecid)),
            )
        };
        assert_eq!((overlapping, index.value), (Status::OverlappingRanges, MARKER_WORD));
    }
}
