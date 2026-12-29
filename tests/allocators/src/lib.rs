//! Allocators that a library is handed.
//!
//! A library that allocates takes `allocator: &dyn Allocator` and never
//! names the global heap; the binary decides what to pass. [`Arena`] cuts
//! blocks from a buffer of the caller. [`Failing`], [`Counting`] and
//! [`Sealed`] wrap another allocator: the first refuses a chosen request,
//! which is how a test reaches every allocation failure of a function, the
//! second counts requests and bytes, and the third refuses every request once
//! the program has finished starting. [`SealedGlobal`] is the same seal for
//! the `#[global_allocator]` of a binary or of a test.
//!
//! The three wrappers keep their counts in atomics and wrap an allocator that
//! threads may share, so code that allocates on several threads is tested
//! with them as well.
//!
//! [`try_box_in`] moves a value into memory from an allocator, or reports
//! that the allocator refused: the stable spelling of `Box::try_new_in`.

#![no_std]
#![expect(unsafe_code, reason = "this crate implements the Allocator and GlobalAlloc traits")]
#![cfg_attr(
    feature = "std",
    expect(
        clippy::disallowed_macros,
        reason = "a GlobalAlloc callback takes no context and cannot allocate, so per-thread counts require thread-local storage"
    )
)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use alloc::boxed::Box;
use core::alloc::{AllocError, Allocator, GlobalAlloc, Layout};
#[expect(
    clippy::disallowed_types,
    reason = "an allocator is called through a shared reference"
)]
use core::cell::Cell;
use core::fmt;
use core::marker::PhantomData;
use core::ptr::{self, NonNull};
use core::sync::atomic;
#[cfg(feature = "std")]
use std::alloc::System;

/// Blocks cut in order from a buffer of the caller, for one thread.
///
/// This is Zig's `FixedBufferAllocator`. A block goes back to the arena when
/// it is the last one cut, so a collection that grows alone grows in place;
/// every other block waits for [`Arena::reset`]. `reset` borrows the arena
/// exclusively while every collection that allocated from it holds a shared
/// borrow, so the arena cannot be reset while one of them is alive:
///
/// ```compile_fail,E0502
/// use allocators::Arena;
///
/// let mut buffer = [0_u8; 64];
/// let mut arena = Arena::new(&mut buffer);
/// let mut bytes = Vec::new_in(&arena);
/// bytes.try_reserve_exact(8).unwrap();
/// arena.reset();
/// bytes.push(1);
/// ```
///
/// Once the collection is dropped, the reset compiles:
///
/// ```
/// use allocators::Arena;
///
/// let mut buffer = [0_u8; 64];
/// let mut arena = Arena::new(&mut buffer);
/// let mut bytes = Vec::new_in(&arena);
/// bytes.try_reserve_exact(8).unwrap();
/// bytes.push(1);
/// drop(bytes);
/// arena.reset();
/// assert_eq!(arena.used(), 0);
/// ```
#[derive(Debug)]
pub struct Arena<'buffer> {
    /// The exclusive borrow of the buffer the blocks are cut from.
    buffer: PhantomData<&'buffer mut [u8]>,
    /// Length of the buffer in bytes. No block ends past it.
    capacity: usize,
    /// First byte of the buffer.
    start: NonNull<u8>,
    /// Offset of the first byte not handed out. Every live block lies below
    /// it, and it is at most `capacity`.
    #[expect(
        clippy::disallowed_types,
        reason = "an allocator is called through a shared reference"
    )]
    used: Cell<usize>,
}

impl<'buffer> Arena<'buffer> {
    /// An arena that cuts its blocks from `buffer`.
    #[expect(
        clippy::disallowed_types,
        reason = "an allocator is called through a shared reference"
    )]
    pub fn new(buffer: &'buffer mut [u8]) -> Self {
        let capacity = buffer.len();
        Self {
            buffer: PhantomData,
            capacity,
            start: NonNull::from(buffer).cast::<u8>(),
            used: Cell::new(0),
        }
    }

    /// Bytes handed out, counting the padding that aligns each block.
    pub const fn used(&self) -> usize {
        self.used.get()
    }

    /// Takes back every block. No collection still holds one: each of them
    /// borrows the arena, and a reset borrows it exclusively.
    pub const fn reset(&mut self) {
        *self.used.get_mut() = 0;
    }

    /// The `size` bytes at `offset`, for an `offset` and a `size` whose sum
    /// is at most `capacity`.
    const fn block(&self, offset: usize, size: usize) -> NonNull<[u8]> {
        // SAFETY: every caller has checked that `offset + size` is at most
        // `capacity`, so the pointer is inside the buffer or one past its end.
        let first = unsafe { self.start.add(offset) };
        NonNull::slice_from_raw_parts(first, size)
    }

    /// Offset of `block` from the start of the buffer.
    fn offset(&self, block: NonNull<u8>) -> Option<usize> {
        block.addr().get().checked_sub(self.start.addr().get())
    }

    /// Reserves room for `layout` after the used part and returns its offset.
    fn reserve(&self, layout: Layout) -> Result<usize, AllocError> {
        let base = self.start.addr().get();
        let unaligned = base.checked_add(self.used.get()).ok_or(AllocError)?;
        let aligned = unaligned.checked_next_multiple_of(layout.align()).ok_or(AllocError)?;
        let offset = aligned.checked_sub(base).ok_or(AllocError)?;
        let end = offset.checked_add(layout.size()).ok_or(AllocError)?;
        if end > self.capacity {
            return Err(AllocError);
        }
        self.used.set(end);
        Ok(offset)
    }
}

// SAFETY: a block is a part of the buffer that no other live block overlaps,
// because `used` moves back only over the last block when it is freed, and in
// `reset`, which no collection can reach while it holds a block. The buffer
// stays borrowed for `'buffer`, a lifetime of the type, so a block stays valid
// until it is freed, the arena is reset, or the borrow ends, which are the
// cases the trait allows.
unsafe impl Allocator for Arena<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let offset = self.reserve(layout)?;
        Ok(self.block(offset, layout.size()))
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // The last block goes back at once; any other waits for `reset`.
        if let Some(offset) = self.offset(ptr)
            && offset.checked_add(layout.size()) == Some(self.used.get())
        {
            self.used.set(offset);
        }
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let offset = self.offset(ptr).ok_or(AllocError)?;
        let is_last = offset.checked_add(old_layout.size()) == Some(self.used.get());
        if is_last && ptr.addr().get().is_multiple_of(new_layout.align()) {
            let end = offset.checked_add(new_layout.size()).ok_or(AllocError)?;
            if end > self.capacity {
                return Err(AllocError);
            }
            self.used.set(end);
            return Ok(self.block(offset, new_layout.size()));
        }
        let grown = self.allocate(new_layout)?;
        // SAFETY: `ptr` is valid for `old_layout.size()` bytes by the contract
        // of `grow`, and `grown` is a new block of at least that size after
        // the used part, so the two do not overlap.
        unsafe {
            ptr::copy_nonoverlapping(ptr.as_ptr(), grown.cast::<u8>().as_ptr(), old_layout.size());
        };
        Ok(grown)
    }
}

/// Grants requests up to a chosen number, refuses every later one, and
/// counts the bytes it has handed out and not taken back.
///
/// A request is an `allocate` or a `grow`; a `shrink` and a `deallocate`
/// always pass. This is Zig's `std.testing.FailingAllocator`: a test runs a
/// function once for each request the function makes, with that request
/// refused, and requires an out-of-memory error and no live byte after each
/// run.
pub struct Failing<'allocator> {
    /// Requests granted before the first refusal.
    fail_at: usize,
    /// Allocator that serves the granted requests and takes back every block.
    inner: &'allocator (dyn Allocator + Sync),
    /// Bytes handed out and not yet taken back.
    live: Count,
    /// Requests made so far, granted or refused.
    requests: Count,
}

impl<'allocator> Failing<'allocator> {
    /// An allocator that passes the first `fail_at` requests to `inner` and
    /// refuses the rest.
    pub const fn new(inner: &'allocator (dyn Allocator + Sync), fail_at: usize) -> Self {
        Self { fail_at, inner, live: Count::starting_at(0), requests: Count::starting_at(0) }
    }

    /// Bytes handed out and not yet taken back.
    pub fn live(&self) -> usize {
        self.live.get()
    }

    /// Requests made so far, granted or refused.
    pub fn requests(&self) -> usize {
        self.requests.get()
    }

    /// Numbers the next request, and says whether it is granted.
    fn admit(&self) -> bool {
        self.requests.raise(1) <= self.fail_at
    }
}

impl fmt::Debug for Failing<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let live = self.live();
        let requests = self.requests();
        f.debug_struct("Failing")
            .field("fail_at", &self.fail_at)
            .field("live", &live)
            .field("requests", &requests)
            .finish_non_exhaustive()
    }
}

// SAFETY: every block comes from `inner` and goes back to `inner`. This type
// only refuses requests, which the trait permits at any time, and counts.
unsafe impl Allocator for Failing<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if !self.admit() {
            return Err(AllocError);
        }
        let block = self.inner.allocate(layout)?;
        let _: usize = self.live.raise(layout.size());
        Ok(block)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: the caller passes a block of this allocator, which `inner`
        // allocated with a layout that `layout` fits.
        unsafe { self.inner.deallocate(ptr, layout) };
        self.live.lower(layout.size());
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        if !self.admit() {
            return Err(AllocError);
        }
        // SAFETY: the caller keeps the contract of `grow` for this allocator,
        // and every block of this allocator is a block of `inner`.
        let grown = unsafe { self.inner.grow(ptr, old_layout, new_layout) }?;
        let _: usize = self.live.raise(new_layout.size().saturating_sub(old_layout.size()));
        Ok(grown)
    }

    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: as for `grow`.
        let shrunk = unsafe { self.inner.shrink(ptr, old_layout, new_layout) }?;
        self.live.lower(old_layout.size().saturating_sub(new_layout.size()));
        Ok(shrunk)
    }
}

/// Passes every request to another allocator and counts it.
///
/// A binary that allocates only while it starts sizes its arena from
/// [`Counting::peak`], and a test proves that a loop allocates nothing from
/// [`Counting::requests`] before and after it.
pub struct Counting<'allocator> {
    /// Allocator that serves every request.
    inner: &'allocator (dyn Allocator + Sync),
    /// Bytes handed out and not yet taken back.
    live: Count,
    /// The largest value `live` has held.
    peak: Count,
    /// Requests granted: each `allocate` and each `grow` that succeeded.
    requests: Count,
}

impl<'allocator> Counting<'allocator> {
    /// An allocator that counts what it passes to `inner`.
    pub const fn new(inner: &'allocator (dyn Allocator + Sync)) -> Self {
        Self {
            inner,
            live: Count::starting_at(0),
            peak: Count::starting_at(0),
            requests: Count::starting_at(0),
        }
    }

    /// Bytes handed out and not yet taken back.
    pub fn live(&self) -> usize {
        self.live.get()
    }

    /// The largest number of bytes that were handed out at one time.
    pub fn peak(&self) -> usize {
        self.peak.get()
    }

    /// Requests granted so far.
    pub fn requests(&self) -> usize {
        self.requests.get()
    }

    /// Records a granted request that hands out `added` more bytes.
    fn granted(&self, added: usize) {
        let _: usize = self.requests.raise(1);
        let live = self.live.raise(added);
        self.peak.raise_to(live);
    }
}

impl fmt::Debug for Counting<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let live = self.live();
        let peak = self.peak();
        let requests = self.requests();
        f.debug_struct("Counting")
            .field("live", &live)
            .field("peak", &peak)
            .field("requests", &requests)
            .finish_non_exhaustive()
    }
}

// SAFETY: every block comes from `inner` and goes back to `inner`; this type
// only counts.
unsafe impl Allocator for Counting<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let block = self.inner.allocate(layout)?;
        self.granted(layout.size());
        Ok(block)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: the caller passes a block of this allocator, which `inner`
        // allocated with a layout that `layout` fits.
        unsafe { self.inner.deallocate(ptr, layout) };
        self.live.lower(layout.size());
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: the caller keeps the contract of `grow` for this allocator,
        // and every block of this allocator is a block of `inner`.
        let grown = unsafe { self.inner.grow(ptr, old_layout, new_layout) }?;
        self.granted(new_layout.size().saturating_sub(old_layout.size()));
        Ok(grown)
    }

    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: as for `grow`.
        let shrunk = unsafe { self.inner.shrink(ptr, old_layout, new_layout) }?;
        self.live.lower(old_layout.size().saturating_sub(new_layout.size()));
        Ok(shrunk)
    }
}

/// Passes requests to another allocator until it is sealed, and refuses
/// every request after that.
///
/// This is static allocation as a checked strategy: the binary allocates what
/// it needs while it starts, seals, and runs. A request after the seal is an
/// out-of-memory error in the function that made it, which a test finds,
/// and not memory use that grows in production. Blocks allocated before the
/// seal stay valid and are freed as usual.
pub struct Sealed<'allocator> {
    /// Allocator that serves the requests made before the seal.
    inner: &'allocator (dyn Allocator + Sync),
    /// Closed by [`Sealed::seal`], and never opened again.
    seal: Seal,
}

impl<'allocator> Sealed<'allocator> {
    /// An allocator that serves from `inner` until it is sealed.
    pub const fn new(inner: &'allocator (dyn Allocator + Sync)) -> Self {
        Self { inner, seal: Seal::open() }
    }

    /// Refuses every later request.
    pub fn seal(&self) {
        self.seal.close();
    }

    /// Whether [`Sealed::seal`] has been called.
    fn is_sealed(&self) -> bool {
        self.seal.is_closed()
    }
}

impl fmt::Debug for Sealed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sealed = self.is_sealed();
        f.debug_struct("Sealed").field("sealed", &sealed).finish_non_exhaustive()
    }
}

// SAFETY: every block comes from `inner` and goes back to `inner`. This type
// only refuses requests, which the trait permits at any time.
unsafe impl Allocator for Sealed<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if self.is_sealed() {
            return Err(AllocError);
        }
        self.inner.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: the caller passes a block of this allocator, which `inner`
        // allocated with a layout that `layout` fits.
        unsafe { self.inner.deallocate(ptr, layout) };
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        if self.is_sealed() {
            return Err(AllocError);
        }
        // SAFETY: the caller keeps the contract of `grow` for this allocator,
        // and every block of this allocator is a block of `inner`.
        unsafe { self.inner.grow(ptr, old_layout, new_layout) }
    }

    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: as for `grow`.
        unsafe { self.inner.shrink(ptr, old_layout, new_layout) }
    }
}

/// The seal of [`Sealed`], for the `#[global_allocator]` of a binary or of a
/// test.
///
/// While it is sealed, a request returns null, and the program ends with
/// "memory allocation of N bytes failed": a hidden allocation anywhere,
/// the standard library included, stops the program where it happens. A
/// binary seals once it has started. A test seals around one call to prove
/// that the call makes no global allocation, and unseals before it asserts.
/// The seal holds for every thread, so a test target that seals runs one test.
pub struct SealedGlobal {
    /// Allocator that serves the requests made while the seal is open.
    inner: &'static (dyn GlobalAlloc + Sync),
    /// Closed while requests are refused.
    seal: Seal,
}

impl SealedGlobal {
    /// A global allocator that serves from `inner` until it is sealed.
    pub const fn new(inner: &'static (dyn GlobalAlloc + Sync)) -> Self {
        Self { inner, seal: Seal::open() }
    }

    /// Refuses every request from now on.
    pub fn seal(&self) {
        self.seal.close();
    }

    /// Serves requests again.
    pub fn unseal(&self) {
        self.seal.reopen();
    }

    /// Whether requests are refused.
    fn is_sealed(&self) -> bool {
        self.seal.is_closed()
    }
}

impl fmt::Debug for SealedGlobal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sealed = self.is_sealed();
        f.debug_struct("SealedGlobal").field("sealed", &sealed).finish_non_exhaustive()
    }
}

// SAFETY: every block comes from `inner` and goes back to `inner`. A null
// pointer is how a global allocator refuses a request.
unsafe impl GlobalAlloc for SealedGlobal {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if self.is_sealed() {
            return ptr::null_mut();
        }
        // SAFETY: the caller keeps the contract of `alloc`, which is the same
        // for `inner`.
        unsafe { self.inner.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller passes a block of this allocator, which `inner`
        // allocated with `layout`.
        unsafe { self.inner.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if self.is_sealed() {
            return ptr::null_mut();
        }
        // SAFETY: the caller keeps the contract of `realloc`, and every block
        // of this allocator is a block of `inner`.
        unsafe { self.inner.realloc(ptr, layout, new_size) }
    }
}

/// A count that threads change with one read-modify-write each.
#[derive(Debug)]
struct Count {
    /// The count. It stops at zero and at `usize::MAX` instead of wrapping.
    #[expect(
        clippy::disallowed_types,
        reason = "the counts of an allocator are shared by threads"
    )]
    value: atomic::AtomicUsize,
}

impl Count {
    /// A count that starts at `value`.
    const fn starting_at(value: usize) -> Self {
        #[expect(clippy::disallowed_types, reason = "the counter that the `value` field declares")]
        let value = atomic::AtomicUsize::new(value);
        Self { value }
    }

    /// Returns the count.
    fn get(&self) -> usize {
        // reason: a count publishes no other memory, and each change is one
        // read-modify-write, so none is lost whatever the order of the threads.
        self.value.load(atomic::Ordering::Relaxed)
    }

    /// Subtracts `amount`.
    fn lower(&self, amount: usize) {
        // reason: a count publishes no other memory, and each update is atomic.
        let order = atomic::Ordering::Relaxed;
        let _: usize = self.value.update(order, order, |count| count.saturating_sub(amount));
    }

    /// Adds `amount` and returns the sum.
    fn raise(&self, amount: usize) -> usize {
        // reason: a count publishes no other memory, and each update is atomic.
        let order = atomic::Ordering::Relaxed;
        let before = self.value.update(order, order, |count| count.saturating_add(amount));
        before.saturating_add(amount)
    }

    /// Raises the count to `value` if it is lower.
    fn raise_to(&self, value: usize) {
        // reason: a count publishes no other memory, and each update is atomic.
        let _: usize = self.value.fetch_max(value, atomic::Ordering::Relaxed);
    }
}

/// A flag that refuses requests while it is closed.
#[derive(Debug)]
struct Seal {
    /// Whether the seal is closed.
    #[expect(clippy::disallowed_types, reason = "the seal of an allocator is shared by threads")]
    closed: atomic::AtomicBool,
}

impl Seal {
    /// A seal that is open.
    const fn open() -> Self {
        #[expect(clippy::disallowed_types, reason = "the flag that the `closed` field declares")]
        let closed = atomic::AtomicBool::new(false);
        Self { closed }
    }

    /// Refuses requests from now on.
    fn close(&self) {
        // reason: the flag publishes no other memory; a thread that misses
        // the store for a moment is granted one request more, which the seal
        // does not have to prevent.
        self.closed.store(true, atomic::Ordering::Relaxed);
    }

    /// Whether requests are refused.
    fn is_closed(&self) -> bool {
        // reason: the flag publishes no other memory, and callers tolerate a brief delay.
        self.closed.load(atomic::Ordering::Relaxed)
    }

    /// Grants requests again.
    fn reopen(&self) {
        // reason: the flag publishes no other memory, and callers tolerate a brief delay.
        self.closed.store(false, atomic::Ordering::Relaxed);
    }
}

/// Moves `value` into memory from `allocator`, or returns the refusal with
/// nothing allocated.
///
/// `Box::new_in` aborts when the allocator refuses, and `Box::try_new_in` is
/// unstable on 1.100.
///
/// # Errors
///
/// [`AllocError`] if `allocator` refuses the block.
pub fn try_box_in<T>(
    value: T,
    allocator: &dyn Allocator,
) -> Result<Box<T, &dyn Allocator>, AllocError> {
    let layout = Layout::new::<T>();
    if layout.size() == 0 {
        // A box of a value without size allocates nothing, so it cannot fail.
        return Ok(Box::new_in(value, allocator));
    }
    let block = allocator.allocate(layout)?.cast::<T>();
    // SAFETY: `block` was allocated with the layout of `T`, so it is aligned
    // and large enough for one `T`, and nothing else refers to it.
    unsafe { block.write(value) };
    // SAFETY: `block` was allocated by `allocator` with the layout of `T` and
    // holds an initialized `T`, which `Box::from_raw_in` requires.
    Ok(unsafe { Box::from_raw_in(block.as_ptr(), allocator) })
}

/// Requests made through the system allocator on one thread.
#[cfg(feature = "std")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocationCounts {
    /// Calls to `alloc`.
    pub alloc: usize,
    /// Calls to `alloc_zeroed`.
    pub alloc_zeroed: usize,
    /// Calls to `realloc`.
    pub realloc: usize,
}

#[cfg(feature = "std")]
impl AllocationCounts {
    /// No requests.
    pub const ZERO: Self = Self { alloc: 0, alloc_zeroed: 0, realloc: 0 };

    /// Returns the requests made since `previous` on the same thread.
    pub const fn since(self, previous: Self) -> Self {
        Self {
            alloc: self.alloc.wrapping_sub(previous.alloc),
            alloc_zeroed: self.alloc_zeroed.wrapping_sub(previous.alloc_zeroed),
            realloc: self.realloc.wrapping_sub(previous.realloc),
        }
    }
}

#[cfg(feature = "std")]
std::thread_local! {
    #[expect(
        clippy::disallowed_types,
        reason = "a GlobalAlloc callback takes no context and cannot allocate, so per-thread counts require a Cell"
    )]
    static COUNTS: Cell<AllocationCounts> = const { Cell::new(AllocationCounts::ZERO) };
}

/// The system allocator with per-thread request counts.
#[cfg(feature = "std")]
pub struct CountingSystem;

#[cfg(feature = "std")]
impl CountingSystem {
    /// Returns this thread's current requests.
    pub fn counts() -> AllocationCounts {
        COUNTS.get()
    }
}

/// Records a request while the thread-local counter is available.
#[cfg(feature = "std")]
fn count<F: FnOnce(&mut AllocationCounts)>(record: F) {
    // reason: during thread teardown the local counter is gone, so skipping the count is expected.
    COUNTS
        .try_with(|cell| {
            let mut counts = cell.get();
            record(&mut counts);
            cell.set(counts);
        })
        .unwrap_or(());
}

#[cfg(feature = "std")]
// SAFETY: the counters do not allocate or unwind. System receives each caller's original
// pointer, size and layout, and each result is returned unchanged.
unsafe impl GlobalAlloc for CountingSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(|counts| counts.alloc = counts.alloc.wrapping_add(1));
        // SAFETY: the caller supplies a nonzero layout, as System requires.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(|counts| counts.alloc_zeroed = counts.alloc_zeroed.wrapping_add(1));
        // SAFETY: the caller supplies a nonzero layout, as System requires.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count(|counts| counts.realloc = counts.realloc.wrapping_add(1));
        // SAFETY: the caller passes a pointer `System` allocated for `layout` and a valid `new_size`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller passes a pointer `System` allocated for the same `layout`.
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use alloc::alloc::Global;
    use alloc::vec::Vec;
    use core::assert_matches;

    use super::*;
    #[cfg(not(feature = "std"))]
    use std::alloc::System;

    /// Returns the address of the first byte of `block`.
    fn address(block: NonNull<[u8]>) -> usize {
        block.cast::<u8>().addr().get()
    }

    #[test]
    fn allocate_cuts_aligned_blocks_in_order() {
        let mut buffer = [0_u8; 64];
        let arena = Arena::new(&mut buffer);
        let byte = arena.allocate(Layout::new::<u8>()).unwrap();
        let word = arena.allocate(Layout::new::<u64>()).unwrap();
        assert_eq!(address(word) % align_of::<u64>(), 0);
        assert!(address(word) > address(byte));
        assert_eq!(arena.used(), address(word) - address(byte) + size_of::<u64>());
    }

    #[test]
    fn allocate_accepts_a_block_as_large_as_the_buffer() {
        let mut buffer = [0_u8; 16];
        let arena = Arena::new(&mut buffer);
        assert_eq!(arena.allocate(Layout::new::<[u8; 16]>()).map(NonNull::len), Ok(16));
    }

    #[test]
    fn allocate_refuses_a_block_one_byte_larger_than_the_buffer() {
        let mut buffer = [0_u8; 16];
        let arena = Arena::new(&mut buffer);
        assert_eq!(arena.allocate(Layout::new::<[u8; 17]>()), Err(AllocError));
        assert_eq!(arena.used(), 0);
    }

    #[test]
    fn grow_extends_the_last_block_in_place() {
        let mut buffer = [0_u8; 256];
        let arena = Arena::new(&mut buffer);
        let mut bytes = Vec::new_in(&arena);
        for byte in 0..100_u8 {
            bytes.try_reserve_exact(1).unwrap();
            bytes.push(byte);
        }
        assert_eq!(arena.used(), bytes.capacity());
        assert_eq!(bytes.last(), Some(&99));
    }

    #[test]
    fn grow_copies_a_block_that_is_not_the_last() {
        let mut buffer = [0_u8; 256];
        let arena = Arena::new(&mut buffer);
        let mut first = Vec::new_in(&arena);
        first.try_reserve_exact(4).unwrap();
        first.extend_from_slice(&[1_u8, 2, 3, 4]);
        let mut second: Vec<u8, &Arena<'_>> = Vec::new_in(&arena);
        second.try_reserve_exact(4).unwrap();
        first.try_reserve_exact(60).unwrap();
        first.push(5);
        assert_eq!(first, [1, 2, 3, 4, 5]);
        assert_eq!(arena.used(), 4 + 4 + 64);
    }

    #[test]
    fn deallocate_takes_back_the_last_block() {
        let mut buffer = [0_u8; 64];
        let arena = Arena::new(&mut buffer);
        let mut bytes: Vec<u8, &Arena<'_>> = Vec::new_in(&arena);
        bytes.try_reserve_exact(32).unwrap();
        drop(bytes);
        assert_eq!(arena.used(), 0);
    }

    #[test]
    fn reset_takes_back_every_block() {
        let mut buffer = [0_u8; 64];
        let mut arena = Arena::new(&mut buffer);
        let first = arena.allocate(Layout::new::<[u8; 40]>()).unwrap();
        assert_eq!(arena.allocate(Layout::new::<[u8; 40]>()), Err(AllocError));
        arena.reset();
        let second = arena.allocate(Layout::new::<[u8; 40]>()).unwrap();
        assert_eq!(address(second), address(first));
    }

    #[test]
    fn allocate_refuses_the_chosen_request_and_every_later_one() {
        let failing = Failing::new(&Global, 2);
        let layout = Layout::new::<u32>();
        let granted = [failing.allocate(layout), failing.allocate(layout)];
        assert_eq!(failing.allocate(layout), Err(AllocError));
        assert_eq!(failing.allocate(layout), Err(AllocError));
        assert_eq!(failing.requests(), 4);
        for block in granted {
            // SAFETY: the block was allocated by `failing` with `layout`.
            unsafe { failing.deallocate(block.unwrap().cast::<u8>(), layout) };
        }
        assert_eq!(failing.live(), 0);
    }

    #[test]
    fn live_counts_the_bytes_of_a_vector_through_growth_and_shrinking() {
        let failing = Failing::new(&Global, usize::MAX);
        let mut words: Vec<u32, &Failing<'_>> = Vec::new_in(&failing);
        words.try_reserve_exact(4).unwrap();
        assert_eq!(failing.live(), 16);
        words.try_reserve_exact(8).unwrap();
        assert_eq!(failing.live(), 32);
        words.shrink_to_fit();
        assert_eq!(failing.live(), 0);
        drop(words);
        assert_eq!(failing.requests(), 2);
    }

    #[test]
    fn grow_is_refused_once_the_requests_run_out() {
        let failing = Failing::new(&Global, 1);
        let mut words: Vec<u32, &Failing<'_>> = Vec::new_in(&failing);
        words.try_reserve_exact(1).unwrap();
        assert_matches!(words.try_reserve_exact(2), Err(_));
        assert_eq!(words.capacity(), 1);
    }

    #[test]
    fn counting_follows_the_requests_and_bytes_of_a_vector() {
        let counting = Counting::new(&Global);
        let mut words: Vec<u32, &Counting<'_>> = Vec::new_in(&counting);
        words.try_reserve_exact(4).unwrap();
        words.try_reserve_exact(8).unwrap();
        words.clear();
        words.shrink_to(2);
        assert_eq!((counting.requests(), counting.live(), counting.peak()), (2, 8, 32));
        drop(words);
        assert_eq!(counting.live(), 0);
    }

    #[test]
    fn sealed_refuses_after_the_seal_and_keeps_earlier_blocks() {
        let heap = Sealed::new(&Global);
        let mut table: Vec<u32, &Sealed<'_>> = Vec::new_in(&heap);
        table.try_reserve_exact(4).unwrap();
        table.push(7);
        heap.seal();
        let mut later: Vec<u32, &Sealed<'_>> = Vec::new_in(&heap);
        assert_matches!(later.try_reserve_exact(1), Err(_));
        assert_matches!(table.try_reserve_exact(8), Err(_));
        table.shrink_to_fit();
        assert_eq!(table, [7]);
    }

    #[test]
    fn sealed_global_returns_null_while_sealed() {
        let heap = SealedGlobal::new(&System);
        let layout = Layout::new::<u64>();
        heap.seal();
        // SAFETY: the layout has a size that is not zero.
        let refused = unsafe { heap.alloc(layout) };
        assert!(refused.is_null());
        heap.unseal();
        // SAFETY: as above.
        let granted = unsafe { heap.alloc(layout) };
        assert!(!granted.is_null());
        heap.seal();
        // SAFETY: `granted` was allocated by `heap` with `layout`.
        let regrown = unsafe { heap.realloc(granted, layout, 16) };
        assert!(regrown.is_null());
        heap.unseal();
        // SAFETY: a refused `realloc` leaves `granted` allocated with `layout`.
        let moved = unsafe { heap.realloc(granted, layout, 16) };
        assert!(!moved.is_null());
        let grown = Layout::new::<[u64; 2]>();
        // SAFETY: `moved` was allocated by `heap` with the layout `grown`.
        unsafe { heap.dealloc(moved, grown) };
    }

    #[test]
    fn try_box_in_moves_the_value_into_memory_from_the_allocator() {
        let counting = Counting::new(&Global);
        let boxed = try_box_in([7_u64; 4], &counting).unwrap();
        assert_eq!(*boxed, [7; 4]);
        assert_eq!((counting.requests(), counting.live()), (1, 32));
        drop(boxed);
        assert_eq!(counting.live(), 0);
    }

    #[test]
    fn try_box_in_returns_the_refusal() {
        let failing = Failing::new(&Global, 0);
        assert_matches!(try_box_in(7_u64, &failing), Err(AllocError));
        assert_eq!(failing.live(), 0);
    }

    #[test]
    fn try_box_in_boxes_a_value_without_size_with_no_request() {
        let failing = Failing::new(&Global, 0);
        assert_matches!(try_box_in((), &failing), Ok(_));
        assert_eq!(failing.requests(), 0);
    }

    #[cfg(feature = "std")]
    #[test]
    fn system_requests_have_distinct_counts_and_preserve_memory() {
        let layout = Layout::from_size_align(1, 1).unwrap();
        let grown_layout = Layout::from_size_align(2, 1).unwrap();
        let before = CountingSystem::counts();
        // SAFETY: a one-byte, byte-aligned allocation has a valid nonzero layout.
        let block = unsafe { CountingSystem.alloc(layout) };
        assert!(!block.is_null());
        // SAFETY: one byte was allocated, and byte values have no additional validity rules.
        unsafe { block.write(73) };
        // SAFETY: same allocation and layout, with a valid nonzero new size.
        let grown = unsafe { CountingSystem.realloc(block, layout, grown_layout.size()) };
        assert!(!grown.is_null());
        // SAFETY: a successful reallocation preserves the initialized first byte.
        let preserved_byte = unsafe { grown.read() };
        assert_eq!(preserved_byte, 73);
        // SAFETY: the one-byte layout is valid and the allocator initializes the memory.
        let zeroed = unsafe { CountingSystem.alloc_zeroed(layout) };
        assert!(!zeroed.is_null());
        // SAFETY: the allocation succeeded and its byte was zeroed.
        let zeroed_byte = unsafe { zeroed.read() };
        assert_eq!(zeroed_byte, 0);
        let after = CountingSystem::counts();
        // SAFETY: `grown` came from reallocating to `grown_layout` and is still live.
        unsafe { CountingSystem.dealloc(grown, grown_layout) };
        // SAFETY: `zeroed` came from allocating `layout` and is still live.
        unsafe { CountingSystem.dealloc(zeroed, layout) };
        assert_eq!(after.since(before), AllocationCounts { alloc: 1, alloc_zeroed: 1, realloc: 1 });
    }

    #[cfg(feature = "std")]
    #[test]
    fn requests_on_another_thread_do_not_change_the_callers_counts() {
        #[expect(
            clippy::disallowed_types,
            reason = "tests use a barrier to align the worker thread as CONC-7 allows"
        )]
        let barrier = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let worker = std::thread::Builder::new()
                .spawn_scoped(scope, || {
                    let _ = barrier.wait();
                    let _ = barrier.wait();
                    let layout = Layout::from_size_align(1, 1).unwrap();
                    // SAFETY: the layout is valid and has nonzero size.
                    let block = unsafe { CountingSystem.alloc(layout) };
                    if !block.is_null() {
                        // SAFETY: the pointer and layout come from the successful request above.
                        unsafe { CountingSystem.dealloc(block, layout) };
                    }
                    let _ = barrier.wait();
                    assert!(!block.is_null());
                })
                .unwrap();
            let _ = barrier.wait();
            let before = CountingSystem::counts();
            let _ = barrier.wait();
            let _ = barrier.wait();
            let after = CountingSystem::counts();
            worker.join().unwrap();
            assert_eq!(after.since(before), AllocationCounts::ZERO);
        });
    }
}
