//! The valid frame: every argument holds what a call of the fixtures needs, so that the one
//! pointer a case changes is all that is wrong with the call, and the export reaches the check
//! that the case names.
//!
//! Each parameter that addresses memory owns one region. A region holds the argument's bytes,
//! and a written region starts as the marker. An address-bound handle lives in its own region and
//! never moves; every other region grows, before the call, to hold the longest argument of the
//! frame, so that an argument moved onto it stays inside it. Memory that arguments point into
//! and no parameter owns, such as the names of a name pair or the workspace of a cursor's
//! metadata, is held by the frame.
//!
//! A handle that every case only reads is opened once per process in a region of its own, and
//! each frame lends that region. A case that would change it gets a handle of its own instead.

use core::ptr::{self, NonNull};

use bittensor_c::metadata::node::CursorNodeMutSlice;
use bittensor_c::runtime::construction::RuntimeTransactionExtensionSlice;
use bittensor_c::slice::{MutSlice, Scratch, SizeMutSlice, Slice, SliceSlice};
use bittensor_c::status::Status;
use bittensor_c::timelock::weights::{UidMutSlice, UidSlice, WeightMutSlice, WeightSlice};

use crate::support::{self, Block, Case, Observation};

/// Bytes an address-bound region keeps after its handle's workspace, so that any other argument
/// of the frame moved onto it stays inside it.
const HEADROOM: usize = 65_536;

/// The region of one parameter.
#[derive(Debug)]
struct Region {
    /// The bytes.
    backing: Backing,
    /// Bytes the argument addresses.
    bytes: usize,
    /// Elements a lent buffer passes as its length.
    elements: usize,
    /// Whether a handle bound to the region's address lives in it, so that it never moves.
    bound: bool,
    /// Whether the argument is caller state that the call reads, which a case that moves it
    /// carries along to the region it moves onto.
    carried: bool,
}

/// The bytes of a region.
#[derive(Debug)]
enum Backing {
    /// Blocks the frame owns, for the alignment of every header type.
    Owned(Vec<Block>),
    /// The region of a handle opened once per process.
    Shared(&'static Opened),
}

impl Region {
    /// A region of `bytes` bytes, each `byte`, that lends `elements` elements.
    fn filled(bytes: usize, elements: usize, byte: u8) -> Self {
        let blocks = vec![
            Block { bytes: [byte; support::BLOCK] };
            bytes.max(support::REGION).div_ceil(support::BLOCK)
        ];
        Self { backing: Backing::Owned(blocks), bytes, elements, bound: false, carried: false }
    }

    /// The blocks of the region.
    fn blocks(&self) -> &[Block] {
        match &self.backing {
            Backing::Owned(blocks) => blocks,
            Backing::Shared(opened) => &opened.blocks,
        }
    }

    /// The first byte of the region.
    fn start(&mut self) -> *mut u8 {
        match &mut self.backing {
            Backing::Owned(blocks) => blocks.as_mut_ptr().cast(),
            Backing::Shared(opened) => opened.start(),
        }
    }
}

/// A handle opened once per process at the start of a region of its own, which never moves and
/// which frames lend to every case that only reads it.
#[derive(Debug)]
pub(crate) struct Opened {
    /// The region, in blocks for the alignment of every header type: the workspace and
    /// [`HEADROOM`] bytes after it.
    blocks: Vec<Block>,
    /// Bytes of the handle.
    handle: usize,
    /// Bytes of the workspace.
    workspace: usize,
}

impl Opened {
    /// The handle of `handle` bytes that `init` opens in a workspace of `workspace` bytes.
    pub(crate) fn new<H, F: FnOnce(MutSlice) -> Option<NonNull<H>>>(
        handle: usize,
        workspace: usize,
        init: F,
    ) -> Self {
        let room = workspace.checked_add(HEADROOM).expect("a workspace fits the address space");
        let mut blocks = vec![
            Block { bytes: [0; support::BLOCK] };
            room.max(support::REGION).div_ceil(support::BLOCK)
        ];
        let opened = init(MutSlice { ptr: blocks.as_mut_ptr().cast(), len: workspace });
        assert_eq!(opened.map(NonNull::cast), NonNull::new(blocks.as_mut_ptr().cast::<u8>()));
        Self { blocks, handle, workspace }
    }

    /// The handle.
    pub(crate) fn handle<H>(&self) -> Option<NonNull<H>> {
        NonNull::new(self.start().cast())
    }

    /// Bytes of the workspace the handle was opened in.
    pub(crate) const fn workspace(&self) -> usize {
        self.workspace
    }

    /// The first byte of the region, where the handle is.
    fn start(&self) -> *mut u8 {
        self.blocks.as_ptr().cast_mut().cast()
    }
}

/// The arguments of a call on a valid frame, one region per parameter.
#[derive(Debug)]
pub(crate) struct Frame {
    /// The region of each parameter, in order, and `None` for a value that addresses no memory.
    regions: Vec<Option<Region>>,
    /// Memory that arguments point into and no parameter owns.
    held: Vec<Vec<Block>>,
}

impl Frame {
    /// A frame of no parameters yet.
    pub(crate) const EMPTY: Self = Self { regions: Vec::new(), held: Vec::new() };

    /// Adds a parameter whose argument is a value that addresses no memory, which the call
    /// passes itself.
    pub(crate) fn scalar(&mut self) {
        self.regions.push(None);
    }

    /// Adds a parameter that reads `bytes`.
    pub(crate) fn input(&mut self, bytes: &[u8]) {
        self.values(bytes);
    }

    /// Adds a parameter that reads one `value`.
    pub(crate) fn value<T>(&mut self, value: T) {
        let mut region = Region::filled(size_of::<T>(), 1, 0);
        // SAFETY: the region holds at least `size_of::<T>()` bytes, aligned to a block, which
        // every header type fits.
        unsafe { region.start().cast::<T>().write(value) };
        self.regions.push(Some(region));
    }

    /// Adds a parameter that reads `values`.
    pub(crate) fn values<T: Copy>(&mut self, values: &[T]) {
        let bytes = size_of_val(values);
        let mut region = Region::filled(bytes, values.len(), 0);
        // SAFETY: the region holds at least `bytes` bytes, aligned to a block, which every
        // header type fits, and the values are `Copy`, so a bytewise copy is a copy of each.
        unsafe { ptr::copy_nonoverlapping(values.as_ptr(), region.start().cast(), values.len()) };
        self.regions.push(Some(region));
    }

    /// Adds a parameter that reads and writes a `T`, which `init` writes first through the
    /// pointer it is given.
    pub(crate) fn initialized<T, F: FnOnce(Option<NonNull<T>>) -> Status>(&mut self, init: F) {
        let mut region = Region::filled(size_of::<T>(), 1, 0);
        let _: Status = init(NonNull::new(region.start().cast()));
        region.carried = true;
        self.regions.push(Some(region));
    }

    /// Adds a parameter that writes `bytes` bytes, which start as the marker.
    pub(crate) fn output(&mut self, bytes: usize) {
        self.outputs::<u8>(bytes);
    }

    /// Adds a parameter that writes `count` values of `T`, whose bytes start as the marker.
    pub(crate) fn outputs<T>(&mut self, count: usize) {
        let bytes = size_of::<T>().checked_mul(count).expect("a frame lends a few elements");
        self.regions.push(Some(Region::filled(bytes, count, support::MARKER)));
    }

    /// Adds a parameter whose argument is a handle of `handle` bytes at the start of a
    /// workspace of `workspace` bytes, bound to its address, and returns the workspace for the
    /// init call that writes the handle.
    pub(crate) fn bound(&mut self, handle: usize, workspace: usize) -> MutSlice {
        let room = workspace.checked_add(HEADROOM).expect("a workspace fits the address space");
        let mut region = Region::filled(room, 1, 0);
        region.bytes = handle;
        region.bound = true;
        let ptr = region.start();
        self.regions.push(Some(region));
        MutSlice { ptr, len: workspace }
    }

    /// Adds a parameter whose argument is the handle `opened`, which the frame lends.
    pub(crate) fn lent(&mut self, opened: &'static Opened) {
        let backing = Backing::Shared(opened);
        let region =
            Region { backing, bytes: opened.handle, elements: 1, bound: true, carried: false };
        self.regions.push(Some(region));
    }

    /// Holds a copy of `bytes`, which no parameter owns, for as long as the frame, and returns
    /// the slice that lends it.
    pub(crate) fn hold(&mut self, bytes: &[u8]) -> Slice {
        let held = self.room(bytes.len());
        // SAFETY: the room holds `bytes.len()` bytes and is a new allocation.
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), held.ptr, bytes.len()) };
        Slice { ptr: held.ptr.cast_const(), len: bytes.len() }
    }

    /// Holds `bytes` zeroed bytes, aligned to a block, which no parameter owns, for as long as
    /// the frame, and returns the slice that lends them for writing.
    pub(crate) fn room(&mut self, bytes: usize) -> MutSlice {
        let mut blocks =
            vec![Block { bytes: [0; support::BLOCK] }; bytes.div_ceil(support::BLOCK).max(1)];
        let ptr = blocks.as_mut_ptr().cast();
        self.held.push(blocks);
        MutSlice { ptr, len: bytes }
    }

    /// Calls `call` with the arguments of `case`, and returns its status and every region it
    /// changed.
    pub(crate) fn observe<F: FnOnce(&Arguments) -> Status>(
        mut self,
        case: Case,
        call: F,
    ) -> Observation {
        let largest = self.regions.iter().flatten().map(|region| region.bytes).max();
        let blocks = largest.unwrap_or(0).max(support::REGION).div_ceil(support::BLOCK);
        for region in self.regions.iter_mut().flatten().filter(|region| !region.bound) {
            if let Backing::Owned(owned) = &mut region.backing
                && owned.len() < blocks
            {
                owned.resize(blocks, Block { bytes: [0; support::BLOCK] });
            }
        }
        self.carry(case);
        let before: Vec<Option<Vec<Block>>> = self
            .regions
            .iter()
            .map(|region| region.as_ref().map(|present| Vec::from(present.blocks())))
            .collect();
        let starts: Vec<*mut u8> = self
            .regions
            .iter_mut()
            .map(|region| match region {
                Some(present) => present.start(),
                None => ptr::null_mut(),
            })
            .collect();
        let pointers = (0..starts.len()).map(|index| case.pointer(&starts, index)).collect();
        let elements = self
            .regions
            .iter()
            .map(|region| region.as_ref().map(|present| present.elements).unwrap_or(0))
            .collect();
        let arguments = Arguments { pointers, elements };
        let status = call(&arguments);
        let mut changed = Vec::new();
        // reason: `before` holds one entry per region, taken from the same regions.
        for (index, (region, earlier)) in self.regions.iter().zip(before).enumerate() {
            if let (Some(after), Some(earlier)) = (region, earlier)
                && after.blocks() != earlier
            {
                let addressed =
                    after.blocks().iter().flat_map(|block| block.bytes).take(after.bytes);
                changed.push((index, addressed.collect()));
            }
        }
        Observation { status, changed }
    }

    /// Copies the state of a carried argument that `case` moves to the start of the region it
    /// moves onto, so that the moved argument is the same state at the new address.
    fn carry(&mut self, case: Case) {
        let Case::Overlap { moved, onto } = case else { return };
        let source = match self.regions.get(usize::from(moved)) {
            Some(Some(region)) if region.carried => {
                (region.blocks().as_ptr(), region.blocks().len())
            }
            Some(_) | None => return,
        };
        if let Some(Some(target)) = self.regions.get_mut(usize::from(onto)) {
            let Backing::Owned(blocks) = &mut target.backing else {
                panic!("a case carries state onto a shared handle, which needs a handle of its own")
            };
            let count = source.1.min(blocks.len());
            // SAFETY: both regions hold at least `count` blocks and are separate allocations; the
            // bytewise copy keeps the provenance of the addresses the state holds.
            unsafe { ptr::copy_nonoverlapping(source.0, blocks.as_mut_ptr(), count) };
        }
    }
}

impl Case {
    /// The pointer the case passes for the parameter at `index`, whose regions start at
    /// `starts`.
    fn pointer(self, starts: &[*mut u8], index: usize) -> *mut u8 {
        let region = match self {
            Self::Null(null) if support::names(null, index) => return ptr::null_mut(),
            Self::Overlap { moved, onto } if support::names(moved, index) => usize::from(onto),
            Self::Present | Self::Null(_) | Self::Overlap { moved: _, onto: _ } => index,
        };
        starts.get(region).copied().unwrap_or(ptr::null_mut())
    }
}

/// The arguments of a call on a valid frame.
#[derive(Debug)]
pub(crate) struct Arguments {
    /// The pointer of each parameter.
    pointers: Vec<*mut u8>,
    /// The elements each lent buffer passes as its length.
    elements: Vec<usize>,
}

impl Arguments {
    /// The argument of the parameter at `index`.
    pub(crate) fn get<A: Argument>(&self, index: usize) -> A {
        A::argument(self.pointers[index], self.elements[index])
    }
}

/// A parameter type of an export, and its argument on a valid frame.
pub(crate) trait Argument {
    /// The argument whose pointer is `pointer` and whose lent buffer, if it has one, holds
    /// `elements` elements.
    fn argument(pointer: *mut u8, elements: usize) -> Self;
}

impl<T> Argument for Option<NonNull<T>> {
    fn argument(pointer: *mut u8, _: usize) -> Self {
        NonNull::new(pointer.cast())
    }
}

/// Implements [`Argument`] for each lent buffer of the header, which is a pointer and a count of
/// elements, with a `*const` or a `*mut` pointer.
///
/// `lent!(const Slice);` expands to:
///
/// ```text
/// impl Argument for Slice {
///     fn argument(pointer: *mut u8, elements: usize) -> Self {
///         Self { ptr: pointer.cast_const().cast(), len: elements }
///     }
/// }
/// ```
macro_rules! lent {
    (const $($carrier:ty),+) => {
        $(
            impl Argument for $carrier {
                fn argument(pointer: *mut u8, elements: usize) -> Self {
                    Self { ptr: pointer.cast_const().cast(), len: elements }
                }
            }
        )+
    };
    (mut $($carrier:ty),+) => {
        $(
            impl Argument for $carrier {
                fn argument(pointer: *mut u8, elements: usize) -> Self {
                    Self { ptr: pointer.cast(), len: elements }
                }
            }
        )+
    };
}

lent!(const Slice, SliceSlice, RuntimeTransactionExtensionSlice, UidSlice, WeightSlice);
lent!(mut MutSlice, Scratch, SizeMutSlice, CursorNodeMutSlice, UidMutSlice, WeightMutSlice);

/// The observation of a call that returned `status` and changed the regions of `changed`, each
/// to the bytes its parameter addresses.
pub(crate) const fn written(status: Status, changed: Vec<(usize, Vec<u8>)>) -> Observation {
    Observation { status, changed }
}
