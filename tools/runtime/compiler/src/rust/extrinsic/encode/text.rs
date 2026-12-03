//! Source shared by the generated signed extrinsic encoders.

/// The input and output operations shared by the generated call walkers.
pub(crate) const CALL_BEFORE_OPTIONAL: &str = "use c::range::{Extent, Lending, RangesError};
use c::slice::Slice;
use crypto::hash::blake2b::Blake2b;
use crypto::hash;
use runtime_interface::input::{self, EncodeError};
use scale::primitive::Primitive;

/// The metadata nesting budget of the current C value.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Depth(u8);

impl Depth {
    /// Enters a child through exactly `edges` metadata edges.
    fn enter(self, edges: u8) -> Result<Self, EncodeError> {
        self.0.checked_sub(edges).map(Self).ok_or(EncodeError::NestingTooDeep)
    }
}

/// A walker of the selected payload of a C union.
type Visit = unsafe fn(*const u8, Depth, &mut Encoder<'_>) -> Result<(), EncodeError>;

/// The C payload selected by a valid variant tag.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Payload {
    /// The tag carries no values.
    Empty,
    /// The selected payload's walker.
    Fields(Visit),
}

/// Where one traversal sends the measured or encoded bytes.
enum Destination<'output> {
    /// Records the extent of each buffer borrowed while measuring.
    Measure(&'output mut Lending),
    /// Writes to the output slice after successful measurement and admission.
    Write(&'output mut [u8]),
    /// Hashes the encoded bytes after successful measurement and admission.
    Hash(&'output mut Blake2b<{ hash::BLAKE2_256_BYTES }>),
}

/// The output position and destination of the traversal.
pub(crate) struct Encoder<'output> {
    /// The destination used on this pass.
    destination: Destination<'output>,
    /// The length of the encoding visited so far.
    position: usize,
}

impl<'output> Encoder<'output> {
    /// Begins the measuring traversal.
    pub(crate) fn measuring(lending: &'output mut Lending) -> Self {
        Self { destination: Destination::Measure(lending), position: 0 }
    }

    /// Begins the writing traversal.
    pub(crate) fn write(output: &'output mut [u8]) -> Self {
        Self { destination: Destination::Write(output), position: 0 }
    }

    /// Begins the traversal that hashes the written bytes.
    pub(crate) fn hash(state: &'output mut Blake2b<{ hash::BLAKE2_256_BYTES }>) -> Self {
        Self { destination: Destination::Hash(state), position: 0 }
    }

    /// Returns the bytes visited.
    pub(crate) const fn len(&self) -> usize {
        self.position
    }

    /// Reserves `count` bytes and returns their slots when writing.
    fn reserve(&mut self, count: usize) -> Result<Option<&mut [u8]>, EncodeError> {
        let end = input::add(self.position, count)?;
        let slots = match &mut self.destination {
            Destination::Measure(_) | Destination::Hash(_) => None,
            Destination::Write(output) => {
                let slots = output.get_mut(self.position..end).ok_or(EncodeError::OutputTooSmall)?;
                Some(slots)
            }
        };
        self.position = end;
        Ok(slots)
    }

    /// Counts or writes initialized bytes.
    fn bytes(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        if let Destination::Hash(state) = &mut self.destination {
            state.update(bytes);
            self.position = input::add(self.position, bytes.len())?;
        } else if let Some(slots) = self.reserve(bytes.len())? {
            // reason: the reservation took exactly as many slots as bytes.
            for (slot, &byte) in slots.iter_mut().zip(bytes) {
                *slot = byte;
            }
        }
        Ok(())
    }

    /// Visits a little-endian scalar.
    ///
    /// # Safety
    ///
    /// The caller initializes this field in the C representation of `T`.
    unsafe fn scalar<T: Primitive>(&mut self, input: *const u8) -> Result<(), EncodeError>
    where
        T::Wire: AsRef<[u8]>,
    {
        // SOUNDNESS: the caller initializes the field as T, including when unaligned.
        let value = unsafe { read::<T>(input) };
        self.bytes(value.to_wire().as_ref())
    }

    /// Checks and visits the C boolean.
    ///
    /// # Safety
    ///
    /// The caller initializes the byte.
    unsafe fn boolean(&mut self, input: *const u8) -> Result<(), EncodeError> {
        // SOUNDNESS: the caller initializes the field as one byte.
        let value = unsafe { read(input) };
        self.bytes(&[u8::from(input::check_bool(value)?)])
    }

    /// Counts or writes a compact integer.
    fn compact(&mut self, value: u128) -> Result<(), EncodeError> {
        if let Destination::Hash(state) = &mut self.destination {
            let mut bytes = [0; scale::compact::MAX_ENCODED_BYTES];
            let len = scale::compact::encode_into(value, &mut bytes)
                .map_err(|_failure| EncodeError::OutputTooSmall)?;
            let encoded = bytes.get(..len).ok_or(EncodeError::InvalidValue)?;
            state.update(encoded);
            self.position = input::add(self.position, len)?;
        } else if let Some(slots) = self.reserve(scale::compact::byte_len(value))? {
            let _: usize = scale::compact::encode_into(value, slots)
                .map_err(|_failure| EncodeError::OutputTooSmall)?;
        }
        Ok(())
    }

    /// Records an input interval when measuring.
    fn borrow(&mut self, start: *const u8, len: usize) -> Result<(), EncodeError> {
        if let Destination::Measure(lending) = &mut self.destination {
            lending.borrow(Extent::elements(start, len)).map_err(|failure| match failure {
                RangesError::InvalidExtent(_) => EncodeError::InvalidArgument,
                RangesError::UnexpectedOverlap => EncodeError::OverlappingRanges,
            })?;
        }
        Ok(())
    }

    /// Reads the C pointer at `field`, then admits its `len`-byte pointee.
    ///
    /// # Safety
    ///
    /// The field is initialized as a pointer and the caller lends its non-null pointee.
    unsafe fn indirect(&mut self, field: *const u8, len: usize, depth: Depth, visit: Visit) -> Result<(), EncodeError> {
        // SOUNDNESS: the caller initializes this pointer.
        let pointer = unsafe { read::<*const u8>(field) };
        if pointer.is_null() {
            return Err(EncodeError::InvalidArgument);
        }
        self.borrow(pointer, len)?;
        // SOUNDNESS: the caller lends the pointee of the admitted C field.
        unsafe { visit(pointer, depth, self) }
    }

    /// Admits a sequence carrier and emits its compact length.
    ///
    /// # Safety
    ///
    /// The C sequence descriptor is initialized and its array is lent for the call.
    unsafe fn sequence(
        &mut self,
        input: *const u8,
        stride: usize,
        alignment: usize,
    ) -> Result<(*const u8, usize), EncodeError> {
        // SOUNDNESS: `Slice` has exactly the pointer-and-size layout of a C sequence descriptor.
        let Slice { ptr, len } = unsafe { read(input) };
        if len != 0 && (ptr.is_null() || !ptr.addr().is_multiple_of(alignment)) {
            return Err(EncodeError::InvalidArgument);
        }
        let bytes = stride.checked_mul(len).ok_or(EncodeError::InvalidArgument)?;
        if isize::try_from(bytes).is_err() {
            return Err(EncodeError::InvalidArgument);
        }
        self.borrow(ptr, bytes)?;
        let count = u32::try_from(len).map_err(|_failure| EncodeError::LengthOverflow)?;
        self.compact(u128::from(count))?;
        Ok((ptr, len))
    }

    /// Counts or copies an admitted span of initialized byte elements.
    ///
    /// # Safety
    ///
    /// The pointer addresses `len` admitted bytes disjoint from the write destination.
    unsafe fn raw_bytes(&mut self, pointer: *const u8, len: usize) -> Result<(), EncodeError> {
        if len == 0 {
            return Ok(());
        }
        if let Destination::Hash(state) = &mut self.destination {
            // SOUNDNESS: measurement admitted the initialized byte span for the call.
            let bytes = unsafe { core::slice::from_raw_parts(pointer, len) };
            state.update(bytes);
            self.position = input::add(self.position, len)?;
        } else if let Some(slots) = self.reserve(len)? {
            // SOUNDNESS: admission established disjointness and the slots span exactly `len`.
            unsafe { core::ptr::copy_nonoverlapping(pointer, slots.as_mut_ptr(), len) };
        }
        Ok(())
    }
";

/// The closing of `Encoder` and helper free functions.
pub(crate) const CALL_AFTER_OPTIONAL: &str = "}

/// Reads one C leaf which may be unaligned.
///
/// # Safety
///
/// The pointer addresses initialized bytes of `T` and its bit pattern is a value of `T`.
unsafe fn read<T: Copy>(pointer: *const u8) -> T {
    // SOUNDNESS: the caller initializes the leaf as this type.
    unsafe { pointer.cast::<T>().read_unaligned() }
}

/// Returns the C layout constant for this target's pointer width.
const fn width(narrow: usize, wide: usize) -> usize {
    if size_of::<usize>() == size_of::<u32>() { narrow } else { wide }
}


";

/// The C character leaf, emitted only when reached.
pub(crate) const CHARACTER: &str = "
    /// Checks and visits the C Unicode scalar.
    ///
    /// # Safety
    ///
    /// The caller initializes the four-byte code point.
    unsafe fn character(&mut self, input: *const u8) -> Result<(), EncodeError> {
        // SOUNDNESS: the caller initializes the field as u32.
        let value = unsafe { read(input) };
        let value = input::check_char(value)?;
        self.bytes(&u32::from(value).to_wire())
    }
";

/// The UTF-8 leaf, emitted only when a C call can carry it.
pub(crate) const STRING: &str = "
    /// Validates a borrowed UTF-8 value and counts or writes its encoding.
    ///
    /// # Safety
    ///
    /// The caller lends the descriptor and its initialized bytes.
    unsafe fn string(&mut self, input: *const u8) -> Result<(), EncodeError> {
        // SOUNDNESS: the caller initializes this byte slice descriptor.
        let bytes: Slice = unsafe { read(input) };
        // SOUNDNESS: the caller lends its bytes.
        let bytes = unsafe { bytes.bytes() }.map_err(|_failure| EncodeError::InvalidArgument)?;
        self.borrow(bytes.as_ptr(), bytes.len())?;
        let _: &str = input::check_utf8(bytes)?;
        let len = u32::try_from(bytes.len()).map_err(|_failure| EncodeError::LengthOverflow)?;
        self.compact(u128::from(len))?;
        self.bytes(bytes)
    }
";
