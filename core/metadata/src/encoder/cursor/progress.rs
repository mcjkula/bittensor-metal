//! What an encoder cursor keeps between pushes: fixed-width 32-bit and byte fields, so one
//! layout serves every target and any bytes are a progress that `EncoderCursor::resume` checks.

use crate::cast;
use crate::cursor::Shape;
use crate::decode::encoding::ByteSliceRef;
use crate::decode::open::{Metadata, MetadataView};
use crate::encoder::cursor::{
    self, Active, ActiveRef, EncodedField, EncoderCursor, Header, Output, Trust,
};
use crate::encoder::position::Position;
use crate::encoder::source::{Fields, SourceKind, Target, TypeSource};
use crate::encoder::{EncodeError, Input};
use crate::registry::TypeId;
use crate::value::{BitSequenceInput, Compact, Scalar};

/// Bytes of an encoder cursor progress.
const PROGRESS_BYTES: usize = 836;

/// Byte strings a target names.
const SPANS: usize = 3;

/// Number of type source kinds.
const SOURCE_KIND_COUNT: usize = 5;

/// Words of one byte string: its offset and its length.
const SPAN_WORDS: usize = 2;

/// Tag of [`Target::Generic`].
const GENERIC: u8 = 0;

/// Sized adapter forwarding [`Output`] calls from any `&mut O` (`O: ?Sized`) to `&mut dyn Output`.
struct BorrowedOutput<'output, O: ?Sized>(&'output mut O);

impl<O: Output + ?Sized> Output for BorrowedOutput<'_, O> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn capacity(&self) -> usize {
        self.0.capacity()
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn read_range(&self, start: usize, end: usize) -> Option<&[u8]> {
        self.0.read_range(start, end)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn write_range(&mut self, start: usize, end: usize) -> Option<&mut [u8]> {
        self.0.write_range(start, end)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn copy_at(&mut self, bytes: &[u8], offset: usize) -> Result<usize, EncodeError> {
        self.0.copy_at(bytes, offset)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn move_down(
        &mut self,
        source: usize,
        destination: usize,
        len: usize,
    ) -> Result<usize, EncodeError> {
        self.0.move_down(source, destination, len)
    }
}

/// Tag of [`Target::Call`].
const CALL: u8 = 1;

/// Tag of [`Target::StorageKey`].
const STORAGE_KEY: u8 = 2;

/// Tag of [`Target::ApiParams`].
const API_PARAMS: u8 = 3;

/// Tag of [`Target::ViewFunctionParams`].
const VIEW_FUNCTION_PARAMS: u8 = 4;

/// The tag of each type source kind.
const SOURCE_KINDS: [(u8, SourceKind); SOURCE_KIND_COUNT] = [
    (0, SourceKind::None),
    (1, SourceKind::Field),
    (2, SourceKind::Parameter),
    (3, SourceKind::TypeId),
    (4, SourceKind::Single),
];

/// Where an encoder cursor is: its position in the current field, its target, the field types
/// still to read and its offsets in the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Progress {
    /// The type expected next and the aggregates around it.
    position: Position,
    /// The offset and length of the storage prefix or view function query id, the entry name and
    /// the hashers of the target.
    spans: [[u32; SPAN_WORDS]; SPANS],
    /// The byte offset of the next field type, or the one type's id.
    source_value: u32,
    /// Field types still to read.
    source_remaining: u32,
    /// Index of the current field.
    field_index: u32,
    /// Number of fields.
    field_count: u32,
    /// Bytes written or staged so far.
    cursor_offset: u32,
    /// Bytes of final output so far.
    final_written: u32,
    /// Where the staged storage key part starts.
    field_start: u32,
    /// What the cursor writes, by tag.
    target: u8,
    /// The pallet index of a call.
    pallet_index: u8,
    /// The call index of a call.
    call_index: u8,
    /// Where the field types are read, by tag.
    source_kind: u8,
}

const _: () = assert!(
    size_of::<Progress>() == PROGRESS_BYTES && align_of::<Progress>() == align_of::<u32>(),
    "an encoder progress has a fixed 32-bit-aligned layout of PROGRESS_BYTES",
);

/// A target as a progress keeps it: a tag, the indexes of a call and the byte strings.
struct TargetWords {
    /// The tag.
    tag: u8,
    /// The pallet index of a call.
    pallet_index: u8,
    /// The call index of a call.
    call_index: u8,
    /// The storage prefix or view function query id, the entry name and the hashers.
    spans: [ByteSliceRef; SPANS],
}

impl TargetWords {
    /// The words of `target`.
    const fn of(target: &Target) -> Self {
        let none = [ByteSliceRef::EMPTY; SPANS];
        match *target {
            Target::Generic => Self { tag: GENERIC, pallet_index: 0, call_index: 0, spans: none },
            Target::Call { pallet_index, call_index } => {
                Self { tag: CALL, pallet_index, call_index, spans: none }
            }
            Target::StorageKey { prefix, name, hashers } => Self {
                tag: STORAGE_KEY,
                pallet_index: 0,
                call_index: 0,
                spans: [prefix, name, hashers],
            },
            Target::ApiParams => {
                Self { tag: API_PARAMS, pallet_index: 0, call_index: 0, spans: none }
            }
            Target::ViewFunctionParams { query_id } => Self {
                tag: VIEW_FUNCTION_PARAMS,
                pallet_index: 0,
                call_index: 0,
                spans: [query_id, ByteSliceRef::EMPTY, ByteSliceRef::EMPTY],
            },
        }
    }
}

impl Progress {
    /// Returns the initial progress for encoding one value of `type_id`.
    pub const fn init_type(type_id: TypeId) -> Self {
        Self {
            position: Position::new(Some(type_id)),
            spans: [[0; SPAN_WORDS]; SPANS],
            source_value: 0,
            source_remaining: 0,
            field_index: 0,
            field_count: 1,
            cursor_offset: 0,
            final_written: 0,
            field_start: 0,
            target: GENERIC,
            pallet_index: 0,
            call_index: 0,
            source_kind: 0,
        }
    }

    /// Records where `cursor` is.
    pub(crate) fn record(cursor: &EncoderCursor<'_>) -> Result<Self, EncodeError> {
        let header = Header {
            output_len: cursor.output_len,
            target: cursor.target,
            type_source: cursor.type_source,
            field_index: cursor.field_index,
            field_count: cursor.field_count,
            cursor_offset: cursor.cursor_offset,
            final_written: cursor.final_written,
            field_start: cursor.field_start,
            max_offset: usize::MAX,
        };
        let packed = PackedHeader::pack(&header)?;
        Ok(Self {
            position: cursor.position,
            spans: packed.spans,
            source_value: packed.source_value,
            source_remaining: packed.source_remaining,
            field_index: packed.field_index,
            field_count: packed.field_count,
            cursor_offset: packed.cursor_offset,
            final_written: packed.final_written,
            field_start: packed.field_start,
            target: packed.target,
            pallet_index: packed.pallet_index,
            call_index: packed.call_index,
            source_kind: packed.source_kind,
        })
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Returns the type of the next value, or `None` when every field is complete, without copying
    /// the progress.
    pub fn expected_type_in_place(
        &self,
        metadata: &MetadataView<'_, '_>,
    ) -> Result<Option<TypeId>, EncodeError> {
        let mut header = Header::EMPTY;
        let _: u32 = self.unpack_header_into(0, &mut header)?;
        ActiveRef { metadata, position: &self.position, header: &header, trust: Trust::Unverified }
            .expected_type()
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Returns whether every field is complete, without copying the progress.
    pub fn done_in_place(&self, metadata: &MetadataView<'_, '_>) -> Result<bool, EncodeError> {
        let mut header = Header::EMPTY;
        let _: u32 = self.unpack_header_into(0, &mut header)?;
        ActiveRef { metadata, position: &self.position, header: &header, trust: Trust::Unverified }
            .done()
    }

    /// Returns the index of the field the cursor is in, which names the field of a failure.
    #[must_use]
    pub const fn error_field(&self) -> u32 {
        self.field_index
    }

    // laws: unverified -- dispatches dynamically through Output trait object during encoding
    /// Completes the encoding in place without copying the progress and returns its length.
    pub fn finalize_in_place(
        &self,
        metadata: &MetadataView<'_, '_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.finalize_into(metadata, output)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Completes the encoding in place into an [`Output`] buffer and returns its length.
    pub fn finalize_into<O: Output + ?Sized>(
        &self,
        metadata: &MetadataView<'_, '_>,
        output: &mut O,
    ) -> Result<usize, EncodeError> {
        let mut borrowed = BorrowedOutput(output);
        self.finalize_dyn(metadata, &mut borrowed)
    }

    /// Returns the cursor over an output of `output_len` bytes that this progress records.
    pub(crate) fn resume<'metadata>(
        &self,
        metadata: &'metadata Metadata<'metadata>,
        output_len: usize,
    ) -> Result<EncoderCursor<'metadata>, EncodeError> {
        let mut header = Header::EMPTY;
        let _: u32 = self.unpack_header_into(output_len, &mut header)?;
        Ok(EncoderCursor {
            metadata,
            output_len: header.output_len,
            position: self.position,
            target: header.target,
            type_source: header.type_source,
            field_index: header.field_index,
            field_count: header.field_count,
            cursor_offset: header.cursor_offset,
            final_written: header.final_written,
            field_start: header.field_start,
            trust: Trust::Unverified,
        })
    }

    // laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
    /// Resets this progress in place to encode one value of `type_id`, without constructing a full
    /// `Progress` on the stack.
    pub fn init_type_in_place(&mut self, type_id: TypeId) {
        self.position.init_in_place(Some(type_id));
        self.spans = [[0; SPAN_WORDS]; SPANS];
        self.source_value = 0;
        self.source_remaining = 0;
        self.field_index = 0;
        self.field_count = 1;
        self.cursor_offset = 0;
        self.final_written = 0;
        self.field_start = 0;
        self.target = GENERIC;
        self.pallet_index = 0;
        self.call_index = 0;
        self.source_kind = 0;
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Initializes this progress in place to encode the call `call_name` of `pallet_name`.
    pub fn init_call_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<(), EncodeError> {
        let prepared = Prepared::call(metadata, pallet_name, call_name)?;
        self.apply_prepared(&prepared);
        Ok(())
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Initializes this progress in place to encode a key of storage entry `entry_name` of
    /// `pallet_name`.
    pub fn init_storage_key_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<(), EncodeError> {
        let prepared = Prepared::storage_key(metadata, pallet_name, entry_name)?;
        self.apply_prepared(&prepared);
        Ok(())
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Initializes this progress in place to encode the parameters of runtime API method
    /// `method_name` of `api_name`.
    pub fn init_api_params_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<(), EncodeError> {
        let prepared = Prepared::api_params(metadata, api_name, method_name)?;
        self.apply_prepared(&prepared);
        Ok(())
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Initializes this progress in place to encode the parameters of view function
    /// `function_name` of `pallet_name`.
    pub fn init_view_function_params_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<(), EncodeError> {
        let prepared = Prepared::view_function_params(metadata, pallet_name, function_name)?;
        self.apply_prepared(&prepared);
        Ok(())
    }

    // laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
    /// Applies `prepared` to this progress in place without copying a full [`Progress`].
    pub fn apply_prepared(&mut self, prepared: &Prepared) {
        self.position.init_in_place(prepared.first);
        self.apply_packed(&prepared.packed);
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes a composite in place, writing to `output` (or measuring when `output` is empty).
    pub fn push_composite_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Composite, 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes the variant `variant_index` of an enum in place.
    pub fn push_variant_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        variant_index: u8,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Variant(variant_index), 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes a sequence of `length` elements in place.
    pub fn push_sequence_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        length: usize,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Sequence, length, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes an array in place.
    pub fn push_array_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Array, 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes a tuple in place.
    pub fn push_tuple_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Tuple, 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes a primitive in place.
    pub fn push_primitive_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        value: &Scalar<'_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Primitive(*value), 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes a compact integer in place.
    pub fn push_compact_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        value: &Compact,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::Compact(*value), 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes a bit sequence in place.
    pub fn push_bit_sequence_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        value: &BitSequenceInput<'_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value_in_place(metadata, &Shape::BitSequence(*value), 0, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes `encoded`, a complete value of the expected field type, in place after validating it.
    pub fn push_encoded_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_encoded_field_in_place(metadata, encoded, EncodedField::Value, output)
    }

    // laws: unverified -- maps fixed-size array elements via core::array::try_map
    /// Pushes `encoded`, the bytes of the expected fixed-length `u8` array field, in place.
    pub fn push_bytes_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_encoded_field_in_place(metadata, encoded, EncodedField::ByteArray, output)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Pushes a typed [`Input`] in place into an [`Output`] buffer.
    pub fn push_input_into<O: Output + ?Sized>(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        value: &Input<'_>,
        sequence_length: usize,
        output: &mut O,
    ) -> Result<usize, EncodeError> {
        let mut header = Header::EMPTY;
        let _: u32 = self.unpack_header_into(output.capacity(), &mut header)?;
        let mut active = Active {
            metadata,
            position: &mut self.position,
            header: &mut header,
            trust: Trust::Unverified,
        };
        let written = active.push_value(value, sequence_length, output)?;
        let packed = PackedHeader::pack(&header)?;
        self.apply_packed(&packed);
        Ok(written)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Pushes `encoded`, a complete value of the expected field type, in place into an [`Output`]
    /// buffer after validating it.
    pub fn push_encoded_into<O: Output + ?Sized>(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
        output: &mut O,
    ) -> Result<usize, EncodeError> {
        self.push_encoded_field_into(metadata, encoded, EncodedField::Value, output)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Pushes `encoded`, the bytes of the expected fixed-length `u8` array field, in place into an
    /// [`Output`] buffer.
    pub fn push_bytes_into<O: Output + ?Sized>(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
        output: &mut O,
    ) -> Result<usize, EncodeError> {
        self.push_encoded_field_into(metadata, encoded, EncodedField::ByteArray, output)
    }

    /// Non-generic finalization over `&mut dyn Output`.
    // reason: keeps 32 bytes of `Header` and `ActiveRef::finalize` state off
    // `bt_metadata_value_encode`'s stack frame on Cortex-M33.
    #[inline(never)]
    fn finalize_dyn(
        &self,
        metadata: &MetadataView<'_, '_>,
        output: &mut dyn Output,
    ) -> Result<usize, EncodeError> {
        let mut header = Header::EMPTY;
        let _: u32 = self.unpack_header_into(output.capacity(), &mut header)?;
        ActiveRef { metadata, position: &self.position, header: &header, trust: Trust::Unverified }
            .finalize(output)
    }

    /// Pushes a typed value directly against this progress.
    fn push_value_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        value: &Input<'_>,
        sequence_length: usize,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_input_into(metadata, value, sequence_length, output)
    }

    /// Pushes an encoded field directly against this progress.
    fn push_encoded_field_in_place(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
        field: EncodedField,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_encoded_field_into(metadata, encoded, field, output)
    }

    /// Pushes an encoded field directly against this progress into an [`Output`] buffer.
    fn push_encoded_field_into<O: Output + ?Sized>(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        encoded: &[u8],
        field: EncodedField,
        output: &mut O,
    ) -> Result<usize, EncodeError> {
        let mut header = Header::EMPTY;
        let _: u32 = self.unpack_header_into(output.capacity(), &mut header)?;
        let mut active = Active {
            metadata,
            position: &mut self.position,
            header: &mut header,
            trust: Trust::Unverified,
        };
        let written = active.push_encoded_value(encoded, field, output)?;
        let packed = PackedHeader::pack(&header)?;
        self.apply_packed(&packed);
        Ok(written)
    }

    /// Unpacks the scalar header directly into `output`, avoiding a by-value `Result<Header, _>`
    /// copy on the caller's stack.
    fn unpack_header_into(
        &self,
        output_len: usize,
        output: &mut Header,
    ) -> Result<u32, EncodeError> {
        let [first, name, hashers] = self.spans.map(|[offset, len]| ByteSliceRef {
            offset: cast::widen_u32_to_usize(offset),
            len: cast::widen_u32_to_usize(len),
        });
        output.target = match self.target {
            GENERIC => Target::Generic,
            CALL => Target::Call { pallet_index: self.pallet_index, call_index: self.call_index },
            STORAGE_KEY => Target::StorageKey { prefix: first, name, hashers },
            API_PARAMS => Target::ApiParams,
            VIEW_FUNCTION_PARAMS => Target::ViewFunctionParams { query_id: first },
            _ => return Err(EncodeError::InvalidCursor),
        };
        let Some(&(_, kind)) = SOURCE_KINDS.iter().find(|&&(tag, _)| tag == self.source_kind)
        else {
            return Err(EncodeError::InvalidCursor);
        };
        output.output_len = output_len;
        output.type_source = TypeSource {
            kind,
            value: cast::widen_u32_to_usize(self.source_value),
            remaining: self.source_remaining,
        };
        output.field_index = self.field_index;
        output.field_count = self.field_count;
        output.cursor_offset = cast::widen_u32_to_usize(self.cursor_offset);
        output.final_written = cast::widen_u32_to_usize(self.final_written);
        output.field_start = cast::widen_u32_to_usize(self.field_start);
        output.max_offset = cast::widen_u32_to_usize(u32::MAX);
        Ok(self.field_count)
    }

    /// Writes a packed scalar header into this progress without touching `position`.
    const fn apply_packed(&mut self, packed: &PackedHeader) {
        self.spans = packed.spans;
        self.source_value = packed.source_value;
        self.source_remaining = packed.source_remaining;
        self.field_index = packed.field_index;
        self.field_count = packed.field_count;
        self.cursor_offset = packed.cursor_offset;
        self.final_written = packed.final_written;
        self.field_start = packed.field_start;
        self.target = packed.target;
        self.pallet_index = packed.pallet_index;
        self.call_index = packed.call_index;
        self.source_kind = packed.source_kind;
    }
}

/// The validated scalar header of a named encoder start, before touching caller storage.
#[derive(Debug, Clone, Copy)]
pub struct Prepared {
    /// The first field's type, or `None` when the target has no fields.
    first: Option<TypeId>,
    /// The packed scalar fields of [`Progress`].
    packed: PackedHeader,
}

impl Prepared {
    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Prepares the header to encode the call `call_name` of `pallet_name`.
    pub fn call(
        metadata: &MetadataView<'_, '_>,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Self, EncodeError> {
        let fields = cursor::call_fields(metadata, pallet_name, call_name)?;
        Self::pack_fields(metadata, &fields)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Prepares the header to encode a key of storage entry `entry_name` of `pallet_name`.
    pub fn storage_key(
        metadata: &MetadataView<'_, '_>,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Self, EncodeError> {
        let fields = cursor::storage_key_fields(metadata, pallet_name, entry_name)?;
        Self::pack_fields(metadata, &fields)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Prepares the header to encode the parameters of runtime API method `method_name` of
    /// `api_name`.
    pub fn api_params(
        metadata: &MetadataView<'_, '_>,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<Self, EncodeError> {
        let fields = cursor::api_params_fields(metadata, api_name, method_name)?;
        Self::pack_fields(metadata, &fields)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Prepares the header to encode the parameters of view function `function_name` of
    /// `pallet_name`.
    pub fn view_function_params(
        metadata: &MetadataView<'_, '_>,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<Self, EncodeError> {
        let fields = cursor::view_function_fields(metadata, pallet_name, function_name)?;
        Self::pack_fields(metadata, &fields)
    }

    /// Packs `fields` after checking every offset fits 32 bits.
    fn pack_fields(metadata: &MetadataView<'_, '_>, fields: &Fields) -> Result<Self, EncodeError> {
        let (first, header) =
            cursor::prepare_fields(metadata, fields, 0, cast::widen_u32_to_usize(u32::MAX))?;
        let packed = PackedHeader::pack(&header)?;
        Ok(Self { first, packed })
    }
}

/// The 32-bit scalar fields of [`Progress`] outside its aggregate stack.
#[derive(Debug, Clone, Copy)]
struct PackedHeader {
    /// Target byte spans.
    spans: [[u32; SPAN_WORDS]; SPANS],
    /// Byte offset of the next field type, or the one type's id.
    source_value: u32,
    /// Field types still to read.
    source_remaining: u32,
    /// Index of the current field.
    field_index: u32,
    /// Number of fields.
    field_count: u32,
    /// Bytes written or staged so far.
    cursor_offset: u32,
    /// Bytes of final output so far.
    final_written: u32,
    /// Where the staged storage key part starts.
    field_start: u32,
    /// Target tag.
    target: u8,
    /// Pallet index of a call.
    pallet_index: u8,
    /// Call index of a call.
    call_index: u8,
    /// Source kind tag.
    source_kind: u8,
}

impl PackedHeader {
    /// Packs `header` into 32-bit progress fields.
    fn pack(header: &Header) -> Result<Self, EncodeError> {
        let target = TargetWords::of(&header.target);
        let mut spans = [[0_u32; SPAN_WORDS]; SPANS];
        // reason: both arrays hold the spans of a target.
        for (word, span) in spans.iter_mut().zip(target.spans) {
            *word = [narrow(span.offset)?, narrow(span.len)?];
        }
        let source = header.type_source;
        let mut source_kind: u8 = 0;
        for (tag, kind) in SOURCE_KINDS {
            if kind == source.kind {
                source_kind = tag;
            }
        }
        Ok(Self {
            spans,
            source_value: narrow(source.value)?,
            source_remaining: source.remaining,
            field_index: header.field_index,
            field_count: header.field_count,
            cursor_offset: narrow(header.cursor_offset)?,
            final_written: narrow(header.final_written)?,
            field_start: narrow(header.field_start)?,
            target: target.tag,
            pallet_index: target.pallet_index,
            call_index: target.call_index,
            source_kind,
        })
    }
}

/// Returns `value` as the 32-bit word a progress keeps.
fn narrow(value: usize) -> Result<u32, EncodeError> {
    let Ok(word) = u32::try_from(value) else { return Err(EncodeError::LengthOverflow) };
    Ok(word)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;
    use crate::decode::census;

    /// One push of the call test.
    type Step = fn(&mut EncoderCursor<'_>, &mut [u8]) -> Result<usize, EncodeError>;

    fn pinned_workspace() -> Vec<u8> {
        alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()]
    }

    /// The span of `offset + 1` bytes at `offset`.
    const fn span(offset: usize) -> ByteSliceRef {
        ByteSliceRef { offset, len: offset.saturating_add(1) }
    }

    /// A cursor of each target and each source kind, with distinct words in every field.
    fn forged<'metadata>(
        metadata: &'metadata Metadata<'metadata>,
    ) -> Vec<EncoderCursor<'metadata>> {
        let targets = [
            Target::Generic,
            Target::Call { pallet_index: 7, call_index: 9 },
            Target::StorageKey { prefix: span(11), name: span(13), hashers: span(17) },
            Target::ApiParams,
            Target::ViewFunctionParams { query_id: span(19) },
        ];
        let mut cursors = Vec::new();
        for (index, target) in targets.into_iter().enumerate() {
            for (tag, kind) in SOURCE_KINDS {
                let mut cursor = EncoderCursor::init_type(metadata, TypeId::new(3), 64);
                cursor.target = target;
                cursor.type_source =
                    TypeSource { kind, value: usize::from(tag) + 23, remaining: 2 };
                cursor.field_index = u32::try_from(index).unwrap();
                cursor.field_count = 5;
                cursor.cursor_offset = 29;
                cursor.final_written = 31;
                cursor.field_start = 37;
                cursors.push(cursor);
            }
        }
        cursors
    }

    #[test]
    fn every_target_and_source_kind_resumes_as_recorded() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        for cursor in forged(&metadata) {
            let progress = cursor.progress().unwrap();
            assert_eq!(EncoderCursor::resume(&metadata, 64, &progress), Ok(cursor));
        }
    }

    #[test]
    fn a_tag_that_names_nothing_is_an_invalid_cursor() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let progress = EncoderCursor::init_type(&metadata, TypeId::new(0), 0).progress().unwrap();
        for tag in [5_u8, 0xFF] {
            let mut target = progress;
            target.target = tag;
            assert_eq!(target.resume(&metadata, 0), Err(EncodeError::InvalidCursor));
            let mut source = progress;
            source.source_kind = tag;
            assert_eq!(source.resume(&metadata, 0), Err(EncodeError::InvalidCursor));
        }
    }

    #[test]
    fn an_offset_beyond_32_bits_is_not_recorded() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let cursor = EncoderCursor::init_type(&metadata, TypeId::new(0), 0);
        let beyond = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
        let mut offset = cursor;
        offset.cursor_offset = beyond;
        assert_eq!(offset.progress(), Err(EncodeError::LengthOverflow));
        let mut written = cursor;
        written.final_written = beyond;
        assert_eq!(written.progress(), Err(EncodeError::LengthOverflow));
        let mut start = cursor;
        start.field_start = beyond;
        assert_eq!(start.progress(), Err(EncodeError::LengthOverflow));
        let mut source = cursor;
        source.type_source = TypeSource { kind: SourceKind::Field, value: beyond, remaining: 1 };
        assert_eq!(source.progress(), Err(EncodeError::LengthOverflow));
        let mut span = cursor;
        span.target =
            Target::ViewFunctionParams { query_id: ByteSliceRef { offset: 0, len: beyond } };
        assert_eq!(span.progress(), Err(EncodeError::LengthOverflow));
    }

    #[test]
    fn a_call_encoded_through_recorded_progress_equals_the_direct_encoding() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let mut direct_output = [0xA5_u8; 16];
        let len = direct_output.len();
        let mut direct = EncoderCursor::init_call(&metadata, b"System", b"remark", len).unwrap();
        let mut resumed_output = direct_output;
        let mut progress = direct.progress().unwrap();
        let steps: [Step; 4] = [
            |cursor, output| cursor.push_sequence(3, output),
            |cursor, output| cursor.push_primitive(&Scalar::U8(1), output),
            |cursor, output| cursor.push_primitive(&Scalar::U8(2), output),
            |cursor, output| cursor.push_primitive(&Scalar::U8(3), output),
        ];
        for step in steps {
            let expected = step(&mut direct, &mut direct_output);
            let mut resumed = EncoderCursor::resume(&metadata, len, &progress).unwrap();
            assert_eq!(step(&mut resumed, &mut resumed_output), expected);
            assert_eq!(resumed, direct);
            progress = resumed.progress().unwrap();
        }
        let resumed = EncoderCursor::resume(&metadata, len, &progress).unwrap();
        assert_eq!(resumed.finalize(&mut resumed_output), direct.finalize(&mut direct_output));
        assert_eq!(resumed_output, direct_output);
        assert_eq!(direct_output.get(..6), Some(&[0, 0, 12, 1, 2, 3][..]));
    }

    #[test]
    fn in_place_encoder_progress_matches_encoder_cursor_and_is_atomic() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let view = &metadata.view();
        let mut direct_output = [0xA5_u8; 16];
        let mut in_place_output = direct_output;
        let mut direct =
            EncoderCursor::init_call(&metadata, b"System", b"remark", direct_output.len()).unwrap();
        let mut progress = Progress::init_type(TypeId::new(0));
        progress.init_call_in_place(view, b"System", b"remark").unwrap();
        assert_eq!(progress.expected_type_in_place(view), direct.expected_type());
        assert_eq!(progress.done_in_place(view), Ok(false));
        assert_eq!(
            progress.push_sequence_in_place(view, 2, &mut in_place_output),
            direct.push_sequence(2, &mut direct_output)
        );
        let before = progress;
        assert_eq!(
            progress.push_primitive_in_place(view, &Scalar::Bool(true), &mut in_place_output),
            Err(EncodeError::InvalidValue)
        );
        assert_eq!(progress, before);
        assert_eq!(
            progress.push_primitive_in_place(view, &Scalar::U8(7), &mut in_place_output),
            direct.push_primitive(&Scalar::U8(7), &mut direct_output)
        );
        assert_eq!(
            progress.push_primitive_in_place(view, &Scalar::U8(9), &mut in_place_output),
            direct.push_primitive(&Scalar::U8(9), &mut direct_output)
        );
        assert_eq!(progress.done_in_place(view), Ok(true));
        assert_eq!(
            progress.finalize_in_place(view, &mut in_place_output),
            direct.finalize(&mut direct_output)
        );
        assert_eq!(in_place_output, direct_output);
        let mut storage_direct = [0xA5_u8; 128];
        let mut storage_in_place = storage_direct;
        let mut cursor =
            EncoderCursor::init_storage_key(&metadata, b"System", b"Account", storage_direct.len())
                .unwrap();
        progress.init_storage_key_in_place(view, b"System", b"Account").unwrap();
        let account = [0x11_u8; 32];
        assert_eq!(
            progress.push_encoded_in_place(view, &account, &mut storage_in_place),
            cursor.push_encoded(&account, &mut storage_direct)
        );
        assert_eq!(
            progress.finalize_in_place(view, &mut storage_in_place),
            cursor.finalize(&mut storage_direct)
        );
        assert_eq!(storage_in_place, storage_direct);
    }
}
