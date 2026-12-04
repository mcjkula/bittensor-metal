//! The checked C traversal of the outer call.

pub mod call_11_0;
pub mod call_11_1;
pub mod call_11_2;
pub mod call_11_3;
pub mod call_11_4;
pub mod call_11_5;
pub mod call_11_6;
pub mod call_11_7;
pub mod call_11_8;
pub mod call_11_9;
pub mod call_12_0;
pub mod call_12_1;
pub mod call_12_3;
pub mod call_13_0;
pub mod call_13_1;
pub mod call_13_5;
pub mod call_13_6;
pub mod call_15_0;
pub mod call_15_2;
pub mod call_15_4;
pub mod call_15_5;
pub mod call_16_0;
pub mod call_16_9;
pub mod call_18_0;
pub mod call_18_3;
pub mod call_21_0;
pub mod call_22_1;
pub mod call_22_2;
pub mod call_22_3;
pub mod call_26_0;
pub mod call_26_1;
pub mod call_27_0;
pub mod call_32_0;
pub mod call_32_1;
pub mod call_32_2;
pub mod call_32_5;
pub mod call_33_2;
pub mod call_33_3;
pub mod call_33_4;
pub mod call_4_0;
pub mod call_4_1;
pub mod input_1054;
pub mod input_1055;
pub mod input_1066;
pub mod input_1074;
pub mod input_1075;
pub mod input_1084;
pub mod input_1085;
pub mod input_1095;
pub mod input_678;
pub mod standalone;
pub mod type0;
pub mod type0_payload0;
pub mod type0_payload1;
pub mod type0_selectors0;
pub mod type1;
pub mod type10;
pub mod type100;
pub mod type101;
pub mod type102;
pub mod type103;
pub mod type104;
pub mod type105;
pub mod type106;
pub mod type107;
pub mod type108;
pub mod type109;
pub mod type109_payload0;
pub mod type10_payload0;
pub mod type11;
pub mod type110;
pub mod type111;
pub mod type112;
pub mod type113;
pub mod type114;
pub mod type115;
pub mod type116;
pub mod type117;
pub mod type118;
pub mod type118_payload0;
pub mod type119;
pub mod type119_payload0;
pub mod type12;
pub mod type120;
pub mod type121;
pub mod type121_payload0;
pub mod type122;
pub mod type123;
pub mod type124;
pub mod type125;
pub mod type125_payload0;
pub mod type126;
pub mod type127;
pub mod type128;
pub mod type129;
pub mod type13;
pub mod type130;
pub mod type131;
pub mod type132;
pub mod type133;
pub mod type134;
pub mod type135;
pub mod type136;
pub mod type136_payload0;
pub mod type137;
pub mod type138;
pub mod type139;
pub mod type14;
pub mod type140;
pub mod type141;
pub mod type142;
pub mod type143;
pub mod type144;
pub mod type144_payload0;
pub mod type145;
pub mod type146;
pub mod type146_payload0;
pub mod type147;
pub mod type148;
pub mod type148_payload0;
pub mod type149;
pub mod type15;
pub mod type150;
pub mod type151;
pub mod type152;
pub mod type153;
pub mod type154;
pub mod type154_payload0;
pub mod type155;
pub mod type156;
pub mod type157;
pub mod type158;
pub mod type159;
pub mod type16;
pub mod type160;
pub mod type161;
pub mod type162;
pub mod type163;
pub mod type164;
pub mod type165;
pub mod type166;
pub mod type167;
pub mod type168;
pub mod type169;
pub mod type169_payload0;
pub mod type16_payload0;
pub mod type17;
pub mod type170;
pub mod type170_payload0;
pub mod type171;
pub mod type171_payload0;
pub mod type172;
pub mod type173;
pub mod type174;
pub mod type175;
pub mod type176;
pub mod type177;
pub mod type178;
pub mod type179;
pub mod type18;
pub mod type180;
pub mod type181;
pub mod type182;
pub mod type183;
pub mod type184;
pub mod type185;
pub mod type186;
pub mod type187;
pub mod type188;
pub mod type189;
pub mod type19;
pub mod type190;
pub mod type191;
pub mod type192;
pub mod type193;
pub mod type194;
pub mod type195;
pub mod type196;
pub mod type197;
pub mod type198;
pub mod type199;
pub mod type199_payload0;
pub mod type199_payload1;
pub mod type199_payload10;
pub mod type199_payload2;
pub mod type199_payload3;
pub mod type199_payload4;
pub mod type199_payload5;
pub mod type199_payload6;
pub mod type199_payload7;
pub mod type199_payload8;
pub mod type199_payload9;
pub mod type199_selectors0;
pub mod type199_selectors1;
pub mod type2;
pub mod type20;
pub mod type200;
pub mod type201;
pub mod type202;
pub mod type203;
pub mod type204;
pub mod type204_payload0;
pub mod type205;
pub mod type205_payload0;
pub mod type206;
pub mod type207;
pub mod type208;
pub mod type209;
pub mod type20_payload0;
pub mod type21;
pub mod type210;
pub mod type211;
pub mod type212;
pub mod type213;
pub mod type214;
pub mod type215;
pub mod type216;
pub mod type217;
pub mod type218;
pub mod type219;
pub mod type22;
pub mod type220;
pub mod type221;
pub mod type222;
pub mod type223;
pub mod type224;
pub mod type225;
pub mod type226;
pub mod type227;
pub mod type228;
pub mod type229;
pub mod type23;
pub mod type230;
pub mod type231;
pub mod type231_payload0;
pub mod type232;
pub mod type233;
pub mod type233_payload0;
pub mod type234;
pub mod type235;
pub mod type24;
pub mod type25;
pub mod type25_payload0;
pub mod type26;
pub mod type27;
pub mod type28;
pub mod type29;
pub mod type3;
pub mod type30;
pub mod type30_payload0;
pub mod type31;
pub mod type31_payload0;
pub mod type32;
pub mod type33;
pub mod type33_payload0;
pub mod type34;
pub mod type34_payload0;
pub mod type35;
pub mod type36;
pub mod type37;
pub mod type38;
pub mod type39;
pub mod type39_payload0;
pub mod type4;
pub mod type40;
pub mod type40_payload0;
pub mod type41;
pub mod type41_payload0;
pub mod type42;
pub mod type42_payload0;
pub mod type43;
pub mod type43_payload0;
pub mod type44;
pub mod type44_payload0;
pub mod type45;
pub mod type45_payload0;
pub mod type45_payload1;
pub mod type45_payload2;
pub mod type45_payload3;
pub mod type45_payload4;
pub mod type45_payload5;
pub mod type45_payload6;
pub mod type45_selectors0;
pub mod type45_selectors1;
pub mod type45_selectors2;
pub mod type46;
pub mod type46_payload0;
pub mod type47;
pub mod type47_payload0;
pub mod type48;
pub mod type48_payload0;
pub mod type49;
pub mod type49_payload0;
pub mod type4_payload0;
pub mod type5;
pub mod type50;
pub mod type50_payload0;
pub mod type51;
pub mod type51_payload0;
pub mod type52;
pub mod type52_payload0;
pub mod type53;
pub mod type53_payload0;
pub mod type53_payload1;
pub mod type53_payload2;
pub mod type53_payload3;
pub mod type53_selectors0;
pub mod type53_selectors1;
pub mod type54;
pub mod type54_payload0;
pub mod type55;
pub mod type55_payload0;
pub mod type56;
pub mod type56_payload0;
pub mod type57;
pub mod type57_payload0;
pub mod type58;
pub mod type58_payload0;
pub mod type59;
pub mod type59_payload0;
pub mod type6;
pub mod type60;
pub mod type60_payload0;
pub mod type61;
pub mod type61_payload0;
pub mod type62;
pub mod type62_payload0;
pub mod type63;
pub mod type63_payload0;
pub mod type64;
pub mod type64_payload0;
pub mod type65;
pub mod type65_payload0;
pub mod type66;
pub mod type66_payload0;
pub mod type67;
pub mod type67_payload0;
pub mod type68;
pub mod type69;
pub mod type6_payload0;
pub mod type7;
pub mod type70;
pub mod type71;
pub mod type72;
pub mod type73;
pub mod type74;
pub mod type75;
pub mod type76;
pub mod type77;
pub mod type78;
pub mod type78_payload0;
pub mod type79;
pub mod type79_payload0;
pub mod type8;
pub mod type80;
pub mod type81;
pub mod type82;
pub mod type83;
pub mod type84;
pub mod type84_payload0;
pub mod type85;
pub mod type86;
pub mod type87;
pub mod type88;
pub mod type89;
pub mod type8_payload0;
pub mod type9;
pub mod type90;
pub mod type91;
pub mod type92;
pub mod type93;
pub mod type94;
pub mod type95;
pub mod type96;
pub mod type97;
pub mod type98;
pub mod type99;
pub mod type9_payload0;

use c::range::{Extent, Lending, RangesError};
use c::slice::Slice;
use crypto::hash;
use crypto::hash::blake2b::Blake2b;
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
                let slots =
                    output.get_mut(self.position..end).ok_or(EncodeError::OutputTooSmall)?;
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
        // SAFETY: the caller initializes the field as T, including when unaligned.
        let value = unsafe { read::<T>(input) };
        self.bytes(value.to_wire().as_ref())
    }

    /// Checks and visits the C boolean.
    ///
    /// # Safety
    ///
    /// The caller initializes the byte.
    unsafe fn boolean(&mut self, input: *const u8) -> Result<(), EncodeError> {
        // SAFETY: the caller initializes the field as one byte.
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
    unsafe fn indirect(
        &mut self,
        field: *const u8,
        len: usize,
        depth: Depth,
        visit: Visit,
    ) -> Result<(), EncodeError> {
        // SAFETY: the caller initializes this pointer.
        let pointer = unsafe { read::<*const u8>(field) };
        if pointer.is_null() {
            return Err(EncodeError::InvalidArgument);
        }
        self.borrow(pointer, len)?;
        // SAFETY: the caller lends the pointee of the admitted C field.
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
        // SAFETY: `Slice` has exactly the pointer-and-size layout of a C sequence descriptor.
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
            // SAFETY: measurement admitted the initialized byte span for the call.
            let bytes = unsafe { core::slice::from_raw_parts(pointer, len) };
            state.update(bytes);
            self.position = input::add(self.position, len)?;
        } else if let Some(slots) = self.reserve(len)? {
            // SAFETY: admission established disjointness and the slots span exactly `len`.
            unsafe { core::ptr::copy_nonoverlapping(pointer, slots.as_mut_ptr(), len) };
        }
        Ok(())
    }
}

/// Reads one C leaf which may be unaligned.
///
/// # Safety
///
/// The pointer addresses initialized bytes of `T` and its bit pattern is a value of `T`.
unsafe fn read<T: Copy>(pointer: *const u8) -> T {
    // SAFETY: the caller initializes the leaf as this type.
    unsafe { pointer.cast::<T>().read_unaligned() }
}

/// Returns the C layout constant for this target's pointer width.
const fn width(narrow: usize, wide: usize) -> usize {
    if size_of::<usize>() == size_of::<u32>() { narrow } else { wide }
}

/// Bytes of the outer call's C carrier.
pub(crate) const CALL_BYTES: usize = width(312, 336);

/// Visits the call, selecting only the active fields.
///
/// # Safety
/// The caller lends the selected call fields and everything they point to.
pub(crate) unsafe fn visit(input: *const u8, encoder: &mut Encoder<'_>) -> Result<(), EncodeError> {
    // SAFETY: the call's selected fields and the objects they lend are initialized.
    unsafe { type0::visit(input, Depth(64), encoder) }
}
