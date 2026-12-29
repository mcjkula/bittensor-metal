//! The frame each case calls an export with, and the status and memory observation it records.
//!
//! Every parameter that addresses memory owns one region of one backing. A written region starts
//! as the marker and every other region as zeros. A case changes one pointer: it is null, or it
//! is the address of another parameter's region. The observation is the status and every region
//! the call changed, with the bytes its parameter addresses.

use core::ops::Range;
use core::ptr;

use bittensor_c::status::Status;

pub(crate) mod fixture;
pub(crate) mod live;
mod parameter;
pub(crate) mod slots;
pub(crate) mod valid;

/// Bytes of the region each parameter owns; every pointee and every lent buffer of a case fits.
const REGION: usize = 2048;

/// What a written region holds before the call.
pub(crate) const MARKER: u8 = 0xA5;

/// Bytes of a lent byte buffer.
const BYTES: usize = 64;

/// Elements of a wider lent buffer and of a values array, and the value of every `size_t`.
const ELEMENTS: usize = 4;

/// Bytes of one block of a backing.
const BLOCK: usize = 64;

/// One block of a backing, aligned for every header type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(64))]
pub(crate) struct Block {
    /// The bytes of the block.
    bytes: [u8; BLOCK],
}

const _: () = assert!(size_of::<Block>() == BLOCK, "a block is its bytes");

/// The one argument a case changes, by the index of its parameter.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Case {
    /// Every pointer is present.
    Present,
    /// The pointer of this parameter is null; a lent buffer keeps its length.
    Null(u8),
    /// The pointer of one parameter is the address of another parameter's region.
    Overlap {
        /// The parameter whose pointer moves.
        moved: u8,
        /// The parameter whose region it moves onto.
        onto: u8,
    },
}

/// The status of a call and each region it changed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Observation {
    /// The status the export returned.
    status: Status,
    /// The index of each changed region, with the bytes its parameter addresses.
    changed: Vec<(usize, Vec<u8>)>,
}

/// A parameter type of an export, and the argument a case passes for it.
pub(crate) trait Parameter {
    /// Bytes the argument addresses, or `None` for a value that addresses no memory.
    fn region() -> Option<usize>;

    /// The argument whose pointer is `pointer`.
    fn argument(pointer: *mut u8) -> Self;
}

/// An export, called through its symbol with one argument per parameter.
pub(crate) trait Export: Copy {
    /// What each parameter addresses, in order, as [`Parameter::region`].
    fn regions() -> Vec<Option<usize>>;

    /// Calls the export with the arguments whose pointers are `pointers`.
    ///
    /// # Safety
    ///
    /// Each pointer is null or valid for reads and writes of [`REGION`] bytes, and no other
    /// reference to those bytes is live.
    unsafe fn call(self, pointers: &[*mut u8]) -> Status;
}

impl<A: Parameter> Export for unsafe extern "C" fn(A) -> Status {
    fn regions() -> Vec<Option<usize>> {
        vec![A::region()]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe { self(A::argument(pointers[0])) }
    }
}

impl<A: Parameter, B: Parameter> Export for unsafe extern "C" fn(A, B) -> Status {
    fn regions() -> Vec<Option<usize>> {
        vec![A::region(), B::region()]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe { self(A::argument(pointers[0]), B::argument(pointers[1])) }
    }
}

impl<A: Parameter, B: Parameter, C: Parameter> Export for unsafe extern "C" fn(A, B, C) -> Status {
    fn regions() -> Vec<Option<usize>> {
        vec![A::region(), B::region(), C::region()]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(A::argument(pointers[0]), B::argument(pointers[1]), C::argument(pointers[2]))
        }
    }
}

impl<A: Parameter, B: Parameter, C: Parameter, D: Parameter> Export
    for unsafe extern "C" fn(A, B, C, D) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![A::region(), B::region(), C::region(), D::region()]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
            )
        }
    }
}

impl<A: Parameter, B: Parameter, C: Parameter, D: Parameter, E: Parameter> Export
    for unsafe extern "C" fn(A, B, C, D, E) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![A::region(), B::region(), C::region(), D::region(), E::region()]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
            )
        }
    }
}

impl<A: Parameter, B: Parameter, C: Parameter, D: Parameter, E: Parameter, F: Parameter> Export
    for unsafe extern "C" fn(A, B, C, D, E, F) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![A::region(), B::region(), C::region(), D::region(), E::region(), F::region()]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
            )
        }
    }
}

impl<
    A: Parameter,
    B: Parameter,
    C: Parameter,
    D: Parameter,
    E: Parameter,
    F: Parameter,
    G: Parameter,
> Export for unsafe extern "C" fn(A, B, C, D, E, F, G) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![
            A::region(),
            B::region(),
            C::region(),
            D::region(),
            E::region(),
            F::region(),
            G::region(),
        ]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
                G::argument(pointers[6]),
            )
        }
    }
}

impl<
    A: Parameter,
    B: Parameter,
    C: Parameter,
    D: Parameter,
    E: Parameter,
    F: Parameter,
    G: Parameter,
    H: Parameter,
> Export for unsafe extern "C" fn(A, B, C, D, E, F, G, H) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![
            A::region(),
            B::region(),
            C::region(),
            D::region(),
            E::region(),
            F::region(),
            G::region(),
            H::region(),
        ]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
                G::argument(pointers[6]),
                H::argument(pointers[7]),
            )
        }
    }
}

impl<
    A: Parameter,
    B: Parameter,
    C: Parameter,
    D: Parameter,
    E: Parameter,
    F: Parameter,
    G: Parameter,
    H: Parameter,
    I: Parameter,
> Export for unsafe extern "C" fn(A, B, C, D, E, F, G, H, I) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![
            A::region(),
            B::region(),
            C::region(),
            D::region(),
            E::region(),
            F::region(),
            G::region(),
            H::region(),
            I::region(),
        ]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
                G::argument(pointers[6]),
                H::argument(pointers[7]),
                I::argument(pointers[8]),
            )
        }
    }
}

impl<
    A: Parameter,
    B: Parameter,
    C: Parameter,
    D: Parameter,
    E: Parameter,
    F: Parameter,
    G: Parameter,
    H: Parameter,
    I: Parameter,
    J: Parameter,
> Export for unsafe extern "C" fn(A, B, C, D, E, F, G, H, I, J) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![
            A::region(),
            B::region(),
            C::region(),
            D::region(),
            E::region(),
            F::region(),
            G::region(),
            H::region(),
            I::region(),
            J::region(),
        ]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
                G::argument(pointers[6]),
                H::argument(pointers[7]),
                I::argument(pointers[8]),
                J::argument(pointers[9]),
            )
        }
    }
}

impl<
    A: Parameter,
    B: Parameter,
    C: Parameter,
    D: Parameter,
    E: Parameter,
    F: Parameter,
    G: Parameter,
    H: Parameter,
    I: Parameter,
    J: Parameter,
    K: Parameter,
> Export for unsafe extern "C" fn(A, B, C, D, E, F, G, H, I, J, K) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![
            A::region(),
            B::region(),
            C::region(),
            D::region(),
            E::region(),
            F::region(),
            G::region(),
            H::region(),
            I::region(),
            J::region(),
            K::region(),
        ]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
                G::argument(pointers[6]),
                H::argument(pointers[7]),
                I::argument(pointers[8]),
                J::argument(pointers[9]),
                K::argument(pointers[10]),
            )
        }
    }
}

impl<
    A: Parameter,
    B: Parameter,
    C: Parameter,
    D: Parameter,
    E: Parameter,
    F: Parameter,
    G: Parameter,
    H: Parameter,
    I: Parameter,
    J: Parameter,
    K: Parameter,
    L: Parameter,
    M: Parameter,
> Export for unsafe extern "C" fn(A, B, C, D, E, F, G, H, I, J, K, L, M) -> Status
{
    fn regions() -> Vec<Option<usize>> {
        vec![
            A::region(),
            B::region(),
            C::region(),
            D::region(),
            E::region(),
            F::region(),
            G::region(),
            H::region(),
            I::region(),
            J::region(),
            K::region(),
            L::region(),
            M::region(),
        ]
    }

    unsafe fn call(self, pointers: &[*mut u8]) -> Status {
        // SAFETY: the caller passes pointers that are null or address a region of `REGION`
        // bytes, which holds every pointee and every lent buffer of the arguments.
        unsafe {
            self(
                A::argument(pointers[0]),
                B::argument(pointers[1]),
                C::argument(pointers[2]),
                D::argument(pointers[3]),
                E::argument(pointers[4]),
                F::argument(pointers[5]),
                G::argument(pointers[6]),
                H::argument(pointers[7]),
                I::argument(pointers[8]),
                J::argument(pointers[9]),
                K::argument(pointers[10]),
                L::argument(pointers[11]),
                M::argument(pointers[12]),
            )
        }
    }
}

impl Observation {
    /// The status the export returned.
    pub(crate) const fn status(&self) -> Status {
        self.status
    }
}

/// Elements of a lent buffer of `T`: [`BYTES`] of a byte, [`ELEMENTS`] of anything wider.
const fn elements<T>() -> usize {
    if size_of::<T>() == 1 { BYTES } else { ELEMENTS }
}

/// Bytes of a lent buffer of `T`.
fn lent<T>() -> Option<usize> {
    size_of::<T>().checked_mul(elements::<T>())
}

/// Bytes of a values array of `T` with its count.
fn values<T>() -> Option<usize> {
    size_of::<T>().checked_mul(ELEMENTS)
}

/// The blocks of the region of parameter `index`.
fn blocks(index: usize) -> Range<usize> {
    let per_region = REGION / BLOCK;
    let start = index.checked_mul(per_region).expect("a frame has a few regions");
    start..start.checked_add(per_region).expect("a frame has a few regions")
}

/// Whether `case` is the parameter at `index`, as a `Case` index.
fn names(case: u8, index: usize) -> bool {
    usize::from(case) == index
}

/// The pointer a case passes for the parameter at `index` of a frame that starts at `base`.
fn pointer(base: *mut u8, case: Case, index: usize) -> *mut u8 {
    let region = match case {
        Case::Null(null) if names(null, index) => return ptr::null_mut(),
        Case::Overlap { moved, onto } if names(moved, index) => usize::from(onto),
        Case::Present | Case::Null(_) | Case::Overlap { moved: _, onto: _ } => index,
    };
    base.wrapping_add(region.checked_mul(REGION).expect("a frame has a few regions"))
}

/// The status of `export` called in `case`, with every region it changed.
///
/// `written` lists the parameters whose pointee or buffer the header lets the export write.
///
/// # Safety
///
/// `export` reads and writes caller memory only through its arguments, within the bytes that
/// their parameter types describe, as every export of the header does; each of those types
/// describes at most [`REGION`] bytes; and `case` names parameters of `export`.
pub(crate) unsafe fn observe<F: Export>(export: F, written: &[usize], case: Case) -> Observation {
    let regions = F::regions();
    let mut backing = vec![Block { bytes: [0; BLOCK] }; blocks(regions.len()).start];
    for &index in written {
        backing[blocks(index)].fill(Block { bytes: [MARKER; BLOCK] });
    }
    let before = backing.clone();
    let base = backing.as_mut_ptr().cast::<u8>();
    let pointers: Vec<*mut u8> =
        (0..regions.len()).map(|index| pointer(base, case, index)).collect();
    // SAFETY: `case` names parameters of the export, so every pointer is null or the start of
    // a region of `backing`, which is `REGION` bytes long and borrowed by nothing else until the
    // call returns; the caller of `observe` guarantees the export touches nothing else and no
    // parameter describes more than `REGION` bytes.
    let status = unsafe { export.call(&pointers) };
    let mut changed = Vec::new();
    for (index, region) in regions.iter().enumerate() {
        let after = &backing[blocks(index)];
        if *after != before[blocks(index)] {
            let addressed = after.iter().flat_map(|block| block.bytes).take(region.unwrap_or(0));
            changed.push((index, addressed.collect()));
        }
    }
    Observation { status, changed }
}

/// The observation of a call that returned `status` and changed nothing.
pub(crate) const fn untouched(status: Status) -> Observation {
    Observation { status, changed: Vec::new() }
}

/// Runs every `(case, expected)` untouched check against `run`, naming the export and case on
/// failure.
pub(crate) fn assert_untouched(name: &str, run: fn(Case) -> Observation, cases: &[(Case, Status)]) {
    for &(case, expected) in cases {
        assert_eq!(run(case), untouched(expected), "{name}: {case:?}");
    }
}

/// Runs every `(case, expected)` untouched check directly through [`observe`].
///
/// # Safety
///
/// As [`observe`].
pub(crate) unsafe fn assert_export_untouched<F: Export>(
    name: &str,
    export: F,
    written: &[usize],
    cases: &[(Case, Status)],
) {
    for &(case, expected) in cases {
        // SAFETY: the caller upholds `observe`'s contract for every case.
        let observed = unsafe { observe(export, written, case) };
        assert_eq!(observed, untouched(expected), "{name}: {case:?}");
    }
}

/// The observation of a call that returned `status` and wrote `size` to the `size_t` of the
/// parameter at `index`, in the byte order of the target.
pub(crate) fn sized(status: Status, index: usize, size: usize) -> Observation {
    let bytes =
        if cfg!(target_endian = "little") { size.to_le_bytes() } else { size.to_be_bytes() };
    Observation { status, changed: vec![(index, Vec::from(bytes))] }
}
