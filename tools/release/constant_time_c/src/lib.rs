//! C entry points of the constant-time programs for firmware.
//!
//! Each firmware target owns the hardware timer, interrupt mask and USB output
//! and holds one caller-allocated session buffer sized and aligned by the query
//! functions below. No global mutable state or allocator is used.

#![no_std]
#![expect(
    unsafe_code,
    reason = "this crate exports the constant-time harness to C firmware (UNSAFE-2 entry 1)"
)]

use core::ffi::c_void;
use core::{ptr, slice};

use constant_time::{Benchmark, Row, TimelockRow, Xoshiro256};
use timing::Choice;
use zeroize::Zeroize as _;

/// Status returned when an operation succeeds.
pub const STATUS_OK: u32 = 0;

/// Status returned when a pointer, alignment, size, program, row or class is rejected.
pub const STATUS_INVALID_ARGUMENT: u32 = 1;

/// Program selector for the general and timelock rows.
pub const PROGRAM_TIMELOCK: u32 = 0;

/// Program selector for the ristretto255 rows.
pub const PROGRAM_RISTRETTO: u32 = 1;

/// Program selector for the ML-KEM-768 decapsulation row.
pub const PROGRAM_ML_KEM: u32 = 2;

/// Rows measured by the general and timelock firmware program.
const TIMELOCK_PROGRAM_ROWS: &[Row] = &[
    Row::PositiveControl,
    Row::TimingSafeEql,
    Row::TimingSafeSelect,
    Row::Secp256k1MulGenerator,
    Row::Timelock(TimelockRow::FrReduceBe),
    Row::Timelock(TimelockRow::G2MulScalar),
    Row::Timelock(TimelockRow::G2MulScalarComb),
    Row::Timelock(TimelockRow::G2MulScalarZero),
    Row::Timelock(TimelockRow::G2MulScalarOne),
    Row::Timelock(TimelockRow::G2MulScalarCombZero),
    Row::Timelock(TimelockRow::G2MulScalarCombOne),
    Row::Timelock(TimelockRow::PairSecret),
    Row::Timelock(TimelockRow::AesGcmSeal),
    Row::Timelock(TimelockRow::G2MulScalarCombAffine),
];

/// Rows measured by the ristretto255 firmware program.
const RISTRETTO_PROGRAM_ROWS: &[Row] = &[Row::Ristretto255MulBase, Row::Ristretto255MulBaseSparse];

/// Rows measured by the ML-KEM-768 firmware program.
const ML_KEM_PROGRAM_ROWS: &[Row] = &[Row::MlKem768Decaps];

/// Magic tag identifying an initialized [`Session`] inside caller storage.
const SESSION_MAGIC: u64 = 0x4D45_5441_4C43_5431;

/// Initial benchmark image copied directly into caller storage so firmware stays off the stack.
static INITIAL_BENCHMARK: Benchmark = Benchmark::EMPTY;

/// Reasons an exported harness call is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CallError {
    /// A pointer, alignment, size, program, row or class is invalid.
    InvalidArgument,
}

/// Caller-owned measurement state kept across samples.
struct Session {
    /// Tag written on initialization and cleared on wipe.
    magic: u64,
    /// Class and input generator shared across all rows of one run.
    generator: Xoshiro256,
    /// Reusable inputs and scratch of the measured rows.
    benchmark: Benchmark,
}

unsafe extern "C" {
    /// Never defined, so a link that keeps a panic path fails on this name.
    fn bittensor_metal_ct_panic_path_survived_optimization() -> !;
}

/// Ends a panic path; the panic handler of `constant_time_link_root` calls it.
pub fn path_survived() -> ! {
    // SAFETY: the symbol is never defined, so a program in which this call survives optimization
    // does not link and the call never runs.
    unsafe { bittensor_metal_ct_panic_path_survived_optimization() }
}

/// Returns the byte length required for one caller-owned constant-time session buffer.
#[unsafe(no_mangle)]
pub extern "C" fn bittensor_metal_ct_session_len() -> usize {
    size_of::<Session>()
}

/// Returns the alignment in bytes required for one caller-owned constant-time session buffer.
#[unsafe(no_mangle)]
pub extern "C" fn bittensor_metal_ct_session_align() -> usize {
    align_of::<Session>()
}

/// Returns the number of rows in `program`, or zero when `program` is unknown.
#[unsafe(no_mangle)]
pub extern "C" fn bittensor_metal_ct_row_count(program: u32) -> usize {
    program_rows(program).map(<[Row]>::len).unwrap_or(0)
}

/// Writes the UTF-8 name pointer and byte length of `index` in `program`.
///
/// # Safety
///
/// When non-null, `output_name` and `output_len` must be valid, aligned writable pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_ct_row_name(
    program: u32,
    index: usize,
    output_name: *mut *const u8,
    output_len: *mut usize,
) -> u32 {
    // SAFETY: the caller upholds the contract stated above, which is the contract of `row_name`.
    status_code(unsafe { row_name(program, index, output_name, output_len) })
}

/// Initializes a caller-owned constant-time session in `storage` with `seed`.
///
/// # Safety
///
/// `storage` must point to `storage_len` writable bytes aligned to
/// [`bittensor_metal_ct_session_align`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_ct_session_init(
    storage: *mut c_void,
    storage_len: usize,
    seed: u64,
) -> u32 {
    // SAFETY: the caller upholds the contract stated above, which is the contract of
    // `session_init`.
    status_code(unsafe { session_init(storage, storage_len, seed) })
}

/// Wipes the caller-owned constant-time session storage with volatile writes.
///
/// # Safety
///
/// `storage` must point to `storage_len` writable bytes when non-null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_ct_session_wipe(
    storage: *mut c_void,
    storage_len: usize,
) -> u32 {
    // SAFETY: the caller upholds the contract stated above, which is the contract of
    // `session_wipe`.
    status_code(unsafe { session_wipe(storage, storage_len) })
}

/// Draws the next binary class (0 or 1) from an initialized session's generator.
///
/// # Safety
///
/// `storage` must point to an initialized session of `storage_len` bytes, and `output_class` must
/// be a valid writable pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_ct_draw_class(
    storage: *mut c_void,
    storage_len: usize,
    output_class: *mut u8,
) -> u32 {
    // SAFETY: the caller upholds the contract stated above, which is the contract of `draw_class`.
    status_code(unsafe { draw_class(storage, storage_len, output_class) })
}

/// Prepares the inputs of `(program, index)` for `class` (0 or 1).
///
/// # Safety
///
/// `storage` must point to an initialized session of `storage_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_ct_prepare(
    storage: *mut c_void,
    storage_len: usize,
    program: u32,
    index: usize,
    class: u8,
) -> u32 {
    // SAFETY: the caller upholds the contract stated above, which is the contract of `prepare`.
    status_code(unsafe { prepare(storage, storage_len, program, index, class) })
}

/// Runs the measured program `(program, index)` once for `class` (0 or 1).
///
/// # Safety
///
/// `storage` must point to an initialized session of `storage_len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_ct_run(
    storage: *mut c_void,
    storage_len: usize,
    program: u32,
    index: usize,
    class: u8,
) -> u32 {
    // SAFETY: the caller upholds the contract stated above, which is the contract of `run`.
    status_code(unsafe { run(storage, storage_len, program, index, class) })
}

/// Returns the status code for `result`.
const fn status_code(result: Result<(), CallError>) -> u32 {
    match result {
        Ok(()) => STATUS_OK,
        Err(CallError::InvalidArgument) => STATUS_INVALID_ARGUMENT,
    }
}

/// Writes the UTF-8 name pointer and byte length of `index` in `program`.
///
/// # Safety
///
/// Arguments must meet the contract of [`bittensor_metal_ct_row_name`].
unsafe fn row_name(
    program: u32,
    index: usize,
    output_name: *mut *const u8,
    output_len: *mut usize,
) -> Result<(), CallError> {
    if output_name.is_null() || output_len.is_null() {
        return Err(CallError::InvalidArgument);
    }
    if !output_name.is_aligned() || !output_len.is_aligned() {
        return Err(CallError::InvalidArgument);
    }
    let Some(rows) = program_rows(program) else { return Err(CallError::InvalidArgument) };
    let Some(row) = rows.get(index) else { return Err(CallError::InvalidArgument) };
    let name = row.name();
    // SAFETY: `output_name` was checked non-null and aligned above, and the caller guarantees
    // validity for one write.
    unsafe { output_name.write(name.as_ptr()) };
    // SAFETY: `output_len` was checked non-null and aligned above, and the caller guarantees
    // validity for one write.
    unsafe { output_len.write(name.len()) };
    Ok(())
}

/// Initializes a caller-owned constant-time session in `storage` with `seed`.
///
/// # Safety
///
/// Arguments must meet the contract of [`bittensor_metal_ct_session_init`].
unsafe fn session_init(
    storage: *mut c_void,
    storage_len: usize,
    seed: u64,
) -> Result<(), CallError> {
    let Some(slot) = session_slot(storage, storage_len) else {
        return Err(CallError::InvalidArgument);
    };
    // SAFETY: `slot` is non-null, aligned to `Session`, and points to caller-owned writable
    // storage of at least `size_of::<Session>()` bytes, so projecting to `magic` stays in bounds.
    let magic_slot = unsafe { &raw mut (*slot).magic };
    // SAFETY: `magic_slot` is valid, aligned and exclusively owned for this write.
    unsafe { magic_slot.write(SESSION_MAGIC) };
    // SAFETY: projecting to `generator` stays in bounds of caller storage.
    let generator_slot = unsafe { &raw mut (*slot).generator };
    // SAFETY: `generator_slot` is valid, aligned and exclusively owned for this write.
    unsafe { generator_slot.write(Xoshiro256::new(seed)) };
    // SAFETY: projecting to `benchmark` stays in bounds of caller storage.
    let benchmark_slot = unsafe { &raw mut (*slot).benchmark };
    // SAFETY: copying from the static `INITIAL_BENCHMARK` directly into caller storage avoids
    // staging a `Benchmark` copy on the stack while initializing every field.
    unsafe { ptr::copy_nonoverlapping(&raw const INITIAL_BENCHMARK, benchmark_slot, 1) };
    Ok(())
}

/// Wipes the caller-owned constant-time session storage with volatile writes.
///
/// # Safety
///
/// Arguments must meet the contract of [`bittensor_metal_ct_session_wipe`].
unsafe fn session_wipe(storage: *mut c_void, storage_len: usize) -> Result<(), CallError> {
    if storage.is_null() || storage_len < size_of::<Session>() {
        return Err(CallError::InvalidArgument);
    }
    // SAFETY: `storage` is non-null and the caller guarantees `storage_len` writable bytes.
    let bytes = unsafe { slice::from_raw_parts_mut(storage.cast::<u8>(), storage_len) };
    bytes.zeroize();
    Ok(())
}

/// Draws the next binary class (0 or 1) from an initialized session's generator.
///
/// # Safety
///
/// Arguments must meet the contract of [`bittensor_metal_ct_draw_class`].
unsafe fn draw_class(
    storage: *mut c_void,
    storage_len: usize,
    output_class: *mut u8,
) -> Result<(), CallError> {
    if output_class.is_null() {
        return Err(CallError::InvalidArgument);
    }
    // SAFETY: caller guarantees valid initialized storage; `admit_session` checks bounds, alignment
    // and initialization magic.
    let Some(session) = (unsafe { admit_session(storage, storage_len) }) else {
        return Err(CallError::InvalidArgument);
    };
    let class = session.generator.draw_class().get();
    // SAFETY: `output_class` was checked non-null and caller guarantees validity for one byte
    // write.
    unsafe { output_class.write(class) };
    Ok(())
}

/// Prepares the inputs of `(program, index)` for `class` (0 or 1).
///
/// # Safety
///
/// Arguments must meet the contract of [`bittensor_metal_ct_prepare`].
unsafe fn prepare(
    storage: *mut c_void,
    storage_len: usize,
    program: u32,
    index: usize,
    class: u8,
) -> Result<(), CallError> {
    let Some(choice) = parse_class(class) else { return Err(CallError::InvalidArgument) };
    let Some(row) = program_rows(program).and_then(|rows| rows.get(index).copied()) else {
        return Err(CallError::InvalidArgument);
    };
    // SAFETY: caller guarantees valid initialized storage; `admit_session` checks bounds, alignment
    // and initialization magic.
    let Some(session) = (unsafe { admit_session(storage, storage_len) }) else {
        return Err(CallError::InvalidArgument);
    };
    session.benchmark.prepare(row, choice, &mut session.generator);
    Ok(())
}

/// Runs the measured program `(program, index)` once for `class` (0 or 1).
///
/// # Safety
///
/// Arguments must meet the contract of [`bittensor_metal_ct_run`].
unsafe fn run(
    storage: *mut c_void,
    storage_len: usize,
    program: u32,
    index: usize,
    class: u8,
) -> Result<(), CallError> {
    let Some(choice) = parse_class(class) else { return Err(CallError::InvalidArgument) };
    let Some(row) = program_rows(program).and_then(|rows| rows.get(index).copied()) else {
        return Err(CallError::InvalidArgument);
    };
    // SAFETY: caller guarantees valid initialized storage; `admit_session` checks bounds, alignment
    // and initialization magic.
    let Some(session) = (unsafe { admit_session(storage, storage_len) }) else {
        return Err(CallError::InvalidArgument);
    };
    session.benchmark.run(row, choice);
    Ok(())
}

/// Returns the row slice for `program`, or `None` for an unknown selector.
const fn program_rows(program: u32) -> Option<&'static [Row]> {
    match program {
        PROGRAM_TIMELOCK => Some(TIMELOCK_PROGRAM_ROWS),
        PROGRAM_RISTRETTO => Some(RISTRETTO_PROGRAM_ROWS),
        PROGRAM_ML_KEM => Some(ML_KEM_PROGRAM_ROWS),
        _ => None,
    }
}

/// Converts a C class byte (0 or 1) to a [`Choice`].
const fn parse_class(class: u8) -> Option<Choice> {
    if class <= 1 { Some(Choice::from_low_bit(class)) } else { None }
}

/// Checks `storage` for non-null, alignment and length, returning a typed pointer.
fn session_slot(storage: *mut c_void, storage_len: usize) -> Option<*mut Session> {
    if storage.is_null() || storage_len < size_of::<Session>() {
        return None;
    }
    let typed = storage.cast::<Session>();
    if !typed.is_aligned() {
        return None;
    }
    Some(typed)
}

/// Admits an initialized [`Session`] from caller storage.
///
/// # Safety
///
/// `storage` must point to `storage_len` valid initialized bytes when non-null.
unsafe fn admit_session<'storage>(
    storage: *mut c_void,
    storage_len: usize,
) -> Option<&'storage mut Session> {
    let slot = session_slot(storage, storage_len)?;
    // SAFETY: `slot` is non-null, aligned and sized for `Session`, so projecting to `magic` stays
    // in bounds of the caller's allocation.
    let magic_ptr = unsafe { &raw const (*slot).magic };
    // SAFETY: `magic_ptr` points to an initialized `u64` field (either written by init or zeroed).
    let magic = unsafe { magic_ptr.read() };
    if magic != SESSION_MAGIC {
        return None;
    }
    // SAFETY: `magic` matches an initialized `Session` and the caller grants exclusive access.
    Some(unsafe { &mut *slot })
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use core::alloc::Layout;
    use core::str;

    use super::*;

    /// Allocates zeroed aligned storage, runs `body`, and releases the allocation.
    fn with_storage(body: impl FnOnce(*mut c_void, usize)) {
        let len = bittensor_metal_ct_session_len();
        let align = bittensor_metal_ct_session_align();
        let Ok(layout) = Layout::from_size_align(len, align) else {
            panic!("session layout must be valid");
        };
        // SAFETY: `layout` has nonzero size (`size_of::<Session>() > 0`).
        let storage = unsafe { alloc::alloc::alloc_zeroed(layout) };
        assert!(!storage.is_null(), "test allocation failed");
        body(storage.cast::<c_void>(), len);
        // SAFETY: `storage` was allocated with `layout` above.
        unsafe { alloc::alloc::dealloc(storage, layout) };
    }

    #[test]
    fn programs_cover_every_row_with_valid_names() {
        assert_eq!(bittensor_metal_ct_row_count(PROGRAM_TIMELOCK), 14);
        assert_eq!(bittensor_metal_ct_row_count(PROGRAM_RISTRETTO), 2);
        assert_eq!(bittensor_metal_ct_row_count(PROGRAM_ML_KEM), 1);
        assert_eq!(bittensor_metal_ct_row_count(99), 0);
        for (program, expected_count) in
            [(PROGRAM_TIMELOCK, 14_usize), (PROGRAM_RISTRETTO, 2), (PROGRAM_ML_KEM, 1)]
        {
            for index in 0..expected_count {
                let mut name_ptr = ptr::null();
                let mut name_len = 0_usize;
                // SAFETY: `name_ptr` and `name_len` are valid aligned stack slots.
                let status = unsafe {
                    bittensor_metal_ct_row_name(
                        program,
                        index,
                        &raw mut name_ptr,
                        &raw mut name_len,
                    )
                };
                assert_eq!(status, STATUS_OK);
                assert!(!name_ptr.is_null());
                assert!(name_len > 0);
                // SAFETY: pointer and length come from a static Rust string slice.
                let bytes = unsafe { slice::from_raw_parts(name_ptr, name_len) };
                let text = str::from_utf8(bytes).expect("row name must be valid utf8");
                assert_ne!(text, "");
            }
        }
    }

    #[test]
    fn session_init_prepare_run_and_wipe_enforce_admission() {
        with_storage(|storage, len| {
            let mut class = 0_u8;
            // SAFETY: storage is valid zeroed memory; uninitialized magic must be rejected.
            let uninit = unsafe { bittensor_metal_ct_draw_class(storage, len, &raw mut class) };
            assert_eq!(uninit, STATUS_INVALID_ARGUMENT);
            // SAFETY: null pointer must be rejected.
            let null_init = unsafe { bittensor_metal_ct_session_init(ptr::null_mut(), len, 7) };
            assert_eq!(null_init, STATUS_INVALID_ARGUMENT);
            // SAFETY: short length must be rejected.
            let short_init = unsafe { bittensor_metal_ct_session_init(storage, len - 1, 7) };
            assert_eq!(short_init, STATUS_INVALID_ARGUMENT);
            // SAFETY: storage meets size and alignment queries.
            let ok_init = unsafe { bittensor_metal_ct_session_init(storage, len, 7) };
            assert_eq!(ok_init, STATUS_OK);
            // SAFETY: initialized session draws a binary class.
            let drew = unsafe { bittensor_metal_ct_draw_class(storage, len, &raw mut class) };
            assert_eq!(drew, STATUS_OK);
            assert!(class <= 1);
            // SAFETY: invalid class 2 is rejected.
            let bad_class =
                unsafe { bittensor_metal_ct_prepare(storage, len, PROGRAM_TIMELOCK, 0, 2) };
            assert_eq!(bad_class, STATUS_INVALID_ARGUMENT);
            // SAFETY: valid prepare on positive control succeeds.
            let prepared =
                unsafe { bittensor_metal_ct_prepare(storage, len, PROGRAM_TIMELOCK, 0, class) };
            assert_eq!(prepared, STATUS_OK);
            // SAFETY: valid run on positive control succeeds.
            let ran = unsafe { bittensor_metal_ct_run(storage, len, PROGRAM_TIMELOCK, 0, class) };
            assert_eq!(ran, STATUS_OK);
            // SAFETY: wipe zeroes the session and invalidates its magic tag.
            let wiped = unsafe { bittensor_metal_ct_session_wipe(storage, len) };
            assert_eq!(wiped, STATUS_OK);
            // SAFETY: wiped storage is rejected again.
            let after_wipe = unsafe { bittensor_metal_ct_draw_class(storage, len, &raw mut class) };
            assert_eq!(after_wipe, STATUS_INVALID_ARGUMENT);
        });
    }
}
