//! The encoder cursor: one value at a time, written straight to the caller's output.
//!
//! The output is fixed when the cursor is made, by its length: zero measures, and any other
//! length writes. A push that needs more output than there is returns the length it needs and
//! changes nothing; a push that fits writes and returns the end of what is written.

use crate::cursor::Shape;
use crate::decode::encoding::StorageKeyEncoding;
use crate::decode::open::{Metadata, MetadataView};
use crate::decode::pallet::StorageHasher;
use crate::encoder::cursor::progress::Progress;
use crate::encoder::position::{Position, Push};
use crate::encoder::source::{self, Fields, SourceKind, Target, TypeSource};
use crate::encoder::{self, EncodeError, Input};
use crate::registry::{Primitive, TypeDef, TypeId};
use crate::value::{BitSequenceInput, Compact, Scalar, walk};
use crate::{cast, storage};

pub mod progress;
mod state;

/// Bytes staged before the first part of a storage key: room for the prefix and its digest.
const FIRST_FIELD_STAGING_RESERVE: usize =
    storage::PREFIX_BYTES + storage::MAX_STORAGE_DIGEST_BYTES;

/// Bytes staged before each later part of a storage key: room for its digest.
const LATER_FIELD_STAGING_RESERVE: usize = storage::MAX_STORAGE_DIGEST_BYTES;

/// The field that follows a completed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PreparedAdvance {
    /// Index of the next field.
    field_index: u32,
    /// The types of the fields after it.
    type_source: TypeSource,
    /// The type of the next field, or `None` after the last.
    type_id: Option<TypeId>,
}

/// What an encoded field must be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EncodedField {
    /// Any value of the expected type.
    Value,
    /// The bytes of a fixed-length `u8` array.
    ByteArray,
}

/// The scalar state of an encoder outside its open aggregate stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Header {
    /// The length of the output the cursor writes; zero measures.
    pub output_len: usize,
    /// What the cursor writes.
    pub target: Target,
    /// The types of the fields after the current one.
    pub type_source: TypeSource,
    /// Index of the current field.
    pub field_index: u32,
    /// Number of fields.
    pub field_count: u32,
    /// Bytes written or staged so far.
    pub cursor_offset: usize,
    /// Bytes of final output so far.
    pub final_written: usize,
    /// Where the staged storage key part starts.
    pub field_start: usize,
    /// Largest offset this cursor representation can store.
    pub max_offset: usize,
}

impl Header {
    /// Placeholder scalar header for in-place unpacking by `Progress::unpack_header_into`.
    pub(crate) const EMPTY: Self = Self {
        output_len: 0,
        target: Target::Generic,
        type_source: TypeSource::EMPTY,
        field_index: 0,
        field_count: 0,
        cursor_offset: 0,
        final_written: 0,
        field_start: 0,
        max_offset: 0,
    };

    /// Returns the staging room before the next storage key part.
    pub(crate) const fn staging_reserve(&self) -> usize {
        if self.final_written == 0 {
            FIRST_FIELD_STAGING_RESERVE
        } else {
            LATER_FIELD_STAGING_RESERVE
        }
    }

    /// Returns whether a write needs more output than there is.
    const fn short(&self, required: usize) -> bool {
        self.output_len != 0 && self.output_len < required
    }

    /// Requires `output` to be the output the cursor was made for, and returns its length.
    const fn check_output(&self, output: &[u8]) -> Result<usize, EncodeError> {
        if output.len() != self.output_len {
            return Err(EncodeError::InvalidCursor);
        }
        Ok(self.output_len)
    }

    /// Adds two offsets within [`Self::max_offset`].
    fn add(&self, left: usize, right: usize) -> Result<usize, EncodeError> {
        let sum = left.checked_add(right).ok_or(EncodeError::LengthOverflow)?;
        if sum > self.max_offset {
            return Err(EncodeError::LengthOverflow);
        }
        Ok(sum)
    }

    /// Returns the storage key encoding of the target.
    const fn storage_key(&self) -> Result<StorageKeyEncoding, EncodeError> {
        let Target::StorageKey { prefix, name, hashers } = self.target else {
            return Err(EncodeError::InvalidCursor);
        };
        Ok(StorageKeyEncoding {
            prefix,
            name,
            key_ty: None,
            hashers,
            field_count: self.field_count,
        })
    }
}

/// Read-only view of an encoder whose aggregate stack stays in place.
pub(crate) struct ActiveRef<'view, 'metadata, 'opened, 'position, 'header> {
    /// The metadata.
    pub metadata: &'view MetadataView<'metadata, 'opened>,
    /// The position in the current field, borrowed in place.
    pub position: &'position Position,
    /// The scalar encoder state, borrowed in place.
    pub header: &'header Header,
}

/// Mutable view of an encoder whose aggregate stack stays in place.
pub(crate) struct Active<'view, 'metadata, 'opened, 'position, 'header> {
    /// The metadata.
    pub metadata: &'view MetadataView<'metadata, 'opened>,
    /// The position in the current field, mutated in place.
    pub position: &'position mut Position,
    /// The scalar encoder state, mutated in place.
    pub header: &'header mut Header,
}

/// Where a completed storage key part goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StorageField {
    /// The part's hasher.
    hasher: StorageHasher,
    /// Where its hashed form starts.
    start: usize,
    /// Where its hashed form ends.
    end: usize,
}

/// A cursor that encodes the values a metadata type, call, storage key or parameter list
/// directs, in pre-order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncoderCursor<'metadata> {
    /// The metadata.
    metadata: &'metadata Metadata<'metadata>,
    /// The length of the output the cursor writes; zero measures.
    output_len: usize,
    /// Where the cursor is in the current field's type.
    position: Position,
    /// What the cursor writes.
    target: Target,
    /// The types of the fields after the current one.
    type_source: TypeSource,
    /// Index of the current field.
    field_index: u32,
    /// Number of fields.
    field_count: u32,
    /// Bytes written or staged so far.
    cursor_offset: usize,
    /// Bytes of final output so far.
    final_written: usize,
    /// Where the staged storage key part starts.
    field_start: usize,
}

impl<'metadata> EncoderCursor<'metadata> {
    /// Returns a cursor that encodes one value of `type_id` to an output of `output_len`
    /// bytes.
    pub const fn init_type(
        metadata: &'metadata Metadata<'metadata>,
        type_id: TypeId,
        output_len: usize,
    ) -> Self {
        Self {
            metadata,
            output_len,
            position: Position::new(Some(type_id)),
            target: Target::Generic,
            type_source: TypeSource::EMPTY,
            field_index: 0,
            field_count: 1,
            cursor_offset: 0,
            final_written: 0,
            field_start: 0,
        }
    }

    /// Returns a cursor that encodes the call `call_name` of the pallet `pallet_name`.
    pub fn init_call(
        metadata: &'metadata Metadata<'metadata>,
        pallet_name: &[u8],
        call_name: &[u8],
        output_len: usize,
    ) -> Result<Self, EncodeError> {
        let view = metadata.view();
        let fields = call_fields(&view, pallet_name, call_name)?;
        Self::init_fields(metadata, &fields, output_len)
    }

    /// Returns a cursor that encodes a key of the storage entry `entry_name` of the pallet
    /// `pallet_name`.
    pub fn init_storage_key(
        metadata: &'metadata Metadata<'metadata>,
        pallet_name: &[u8],
        entry_name: &[u8],
        output_len: usize,
    ) -> Result<Self, EncodeError> {
        let view = metadata.view();
        let fields = storage_key_fields(&view, pallet_name, entry_name)?;
        Self::init_fields(metadata, &fields, output_len)
    }

    /// Returns a cursor that encodes the parameters of the method `method_name` of the runtime
    /// API `api_name`.
    pub fn init_api_params(
        metadata: &'metadata Metadata<'metadata>,
        api_name: &[u8],
        method_name: &[u8],
        output_len: usize,
    ) -> Result<Self, EncodeError> {
        let view = metadata.view();
        let fields = api_params_fields(&view, api_name, method_name)?;
        Self::init_fields(metadata, &fields, output_len)
    }

    /// Returns a cursor that encodes the parameters of the view function `function_name` of
    /// the pallet `pallet_name`.
    pub fn init_view_function_params(
        metadata: &'metadata Metadata<'metadata>,
        pallet_name: &[u8],
        function_name: &[u8],
        output_len: usize,
    ) -> Result<Self, EncodeError> {
        let view = metadata.view();
        let fields = view_function_fields(&view, pallet_name, function_name)?;
        Self::init_fields(metadata, &fields, output_len)
    }

    /// Returns a cursor over an output of `output_len` bytes that continues from `progress`.
    pub fn resume(
        metadata: &'metadata Metadata<'metadata>,
        output_len: usize,
        progress: &Progress,
    ) -> Result<Self, EncodeError> {
        progress.resume(metadata, output_len)
    }

    /// Returns where the cursor is, for [`Self::resume`].
    pub fn progress(&self) -> Result<Progress, EncodeError> {
        Progress::record(self)
    }

    /// Returns the type of the next value, or `None` when every field is complete.
    pub fn expected_type(&self) -> Result<Option<TypeId>, EncodeError> {
        let header = self.header();
        let view = self.metadata.view();
        ActiveRef { metadata: &view, position: &self.position, header: &header }.expected_type()
    }

    /// Returns whether every field is complete.
    pub fn done(&self) -> Result<bool, EncodeError> {
        let header = self.header();
        let view = self.metadata.view();
        ActiveRef { metadata: &view, position: &self.position, header: &header }.done()
    }

    /// Returns the index of the field the cursor is in, which names the field of a failure.
    pub const fn error_field(&self) -> u32 {
        self.field_index
    }

    /// Completes the encoding and returns its length.
    pub fn finalize(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        let header = self.header();
        let view = self.metadata.view();
        ActiveRef { metadata: &view, position: &self.position, header: &header }.finalize(output)
    }

    /// Pushes a composite, whose fields follow.
    pub fn push_composite(&mut self, output: &mut [u8]) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Composite, 0, output)
    }

    /// Pushes the variant `variant_index` of an enum, whose fields follow.
    pub fn push_variant(
        &mut self,
        variant_index: u8,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Variant(variant_index), 0, output)
    }

    /// Pushes a sequence of `length` elements, which follow.
    pub fn push_sequence(
        &mut self,
        length: usize,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Sequence, length, output)
    }

    /// Pushes an array, whose elements follow.
    pub fn push_array(&mut self, output: &mut [u8]) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Array, 0, output)
    }

    /// Pushes a tuple, whose items follow.
    pub fn push_tuple(&mut self, output: &mut [u8]) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Tuple, 0, output)
    }

    /// Pushes a primitive.
    pub fn push_primitive(
        &mut self,
        value: &Scalar<'_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Primitive(*value), 0, output)
    }

    /// Pushes a compact integer.
    pub fn push_compact(
        &mut self,
        value: &Compact,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value(&Shape::Compact(*value), 0, output)
    }

    /// Pushes a bit sequence.
    pub fn push_bit_sequence(
        &mut self,
        value: &BitSequenceInput<'_>,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_value(&Shape::BitSequence(*value), 0, output)
    }

    /// Pushes `encoded`, a complete value of the expected field type, after validating it.
    pub fn push_encoded(
        &mut self,
        encoded: &[u8],
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        self.push_encoded_value(encoded, EncodedField::Value, output)
    }

    /// Pushes `encoded`, the bytes of the expected fixed-length `u8` array field.
    pub fn push_bytes(&mut self, encoded: &[u8], output: &mut [u8]) -> Result<usize, EncodeError> {
        self.push_encoded_value(encoded, EncodedField::ByteArray, output)
    }

    /// Starts a cursor over the fields of `fields`.
    fn init_fields(
        metadata: &'metadata Metadata<'metadata>,
        fields: &Fields,
        output_len: usize,
    ) -> Result<Self, EncodeError> {
        let view = metadata.view();
        let (first, header) = prepare_fields(&view, fields, output_len, usize::MAX)?;
        Ok(Self {
            metadata,
            output_len: header.output_len,
            position: Position::new(first),
            target: header.target,
            type_source: header.type_source,
            field_index: header.field_index,
            field_count: header.field_count,
            cursor_offset: header.cursor_offset,
            final_written: header.final_written,
            field_start: header.field_start,
        })
    }

    /// Pushes a typed value.
    fn push_value(
        &mut self,
        value: &Input<'_>,
        sequence_length: usize,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let mut header = self.header();
        let view = self.metadata.view();
        let mut active =
            Active { metadata: &view, position: &mut self.position, header: &mut header };
        let written = active.push_value(value, sequence_length, output)?;
        self.apply_header(&header);
        Ok(written)
    }

    /// Pushes an encoded field.
    fn push_encoded_value(
        &mut self,
        encoded: &[u8],
        field: EncodedField,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let mut header = self.header();
        let view = self.metadata.view();
        let mut active =
            Active { metadata: &view, position: &mut self.position, header: &mut header };
        let written = active.push_encoded_value(encoded, field, output)?;
        self.apply_header(&header);
        Ok(written)
    }

    /// Copies out the scalar fields outside the aggregate stack.
    const fn header(&self) -> Header {
        Header {
            output_len: self.output_len,
            target: self.target,
            type_source: self.type_source,
            field_index: self.field_index,
            field_count: self.field_count,
            cursor_offset: self.cursor_offset,
            final_written: self.final_written,
            field_start: self.field_start,
            max_offset: usize::MAX,
        }
    }

    /// Writes updated scalar fields back into this cursor.
    const fn apply_header(&mut self, header: &Header) {
        self.target = header.target;
        self.type_source = header.type_source;
        self.field_index = header.field_index;
        self.field_count = header.field_count;
        self.cursor_offset = header.cursor_offset;
        self.final_written = header.final_written;
        self.field_start = header.field_start;
    }
}

impl ActiveRef<'_, '_, '_, '_, '_> {
    /// Returns the type of the next value, or `None` when every field is complete.
    pub(crate) fn expected_type(&self) -> Result<Option<TypeId>, EncodeError> {
        let _: &Target = self.validate_state()?;
        self.position.expected_type()
    }

    /// Returns whether every field is complete.
    pub(crate) fn done(&self) -> Result<bool, EncodeError> {
        if self.validate_state().is_err() {
            return Err(EncodeError::InvalidCursor);
        }
        Ok(self.header.field_index == self.header.field_count && self.position.done()?)
    }

    /// Completes the encoding and returns its length.
    pub(crate) fn finalize(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        let _: usize = self.header.check_output(output)?;
        let target = self.validate_state()?;
        if self.header.field_index != self.header.field_count {
            return Err(EncodeError::Incomplete);
        }
        let required = self.header.final_written;
        match *target {
            Target::StorageKey { prefix: _, name: _, hashers: _ } if required == 0 => {
                return self.finalize_bare_storage_key(output);
            }
            Target::Generic
            | Target::ApiParams
            | Target::StorageKey { prefix: _, name: _, hashers: _ } => {}
            Target::Call { pallet_index: _, call_index: _ } => {
                if self.header.short(required) {
                    return Ok(required);
                }
                let _: usize = write_call_prefix(self.header, output)?;
            }
            Target::ViewFunctionParams { query_id } => {
                let query_id = self.metadata.byte_slice(query_id).map_err(encoder::looked_up)?;
                if self.header.short(required) {
                    return Ok(required);
                }
                if self.header.output_len != 0 {
                    let _: usize = encoder::copy_at(query_id, 0, output)?;
                }
            }
        }
        Ok(required)
    }

    /// Writes the prefix that is the whole key of an entry without parts.
    // reason: keeps the 32-byte storage prefix buffer out of finalize_in_place on Cortex-M33 (PR2).
    #[inline(never)]
    fn finalize_bare_storage_key(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        if self.header.output_len < storage::PREFIX_BYTES {
            return Ok(storage::PREFIX_BYTES);
        }
        write_storage_prefix(self.metadata, self.header, output)
    }

    /// Checks the state, including the position in the current field.
    fn validate_state(&self) -> Result<&Target, EncodeError> {
        let target = state::outer(self.metadata, self.position, self.header)?;
        let _: Option<TypeId> = self.position.validate_state(self.metadata)?;
        Ok(target)
    }
}

impl Active<'_, '_, '_, '_, '_> {
    /// Pushes a typed value in place.
    pub(crate) fn push_value(
        &mut self,
        value: &Input<'_>,
        sequence_length: usize,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let _: usize = self.header.check_output(output)?;
        let target = *state::outer(self.metadata, self.position, self.header)?;
        let push = self.position.prepare_push(self.metadata, value, sequence_length)?;
        match target {
            Target::StorageKey { prefix: _, name: _, hashers: _ } => {
                self.push_storage(value, push, output)
            }
            Target::Generic
            | Target::Call { pallet_index: _, call_index: _ }
            | Target::ApiParams
            | Target::ViewFunctionParams { query_id: _ } => self.push_plain(value, push, output),
        }
    }

    /// Pushes an encoded field in place.
    pub(crate) fn push_encoded_value(
        &mut self,
        encoded: &[u8],
        field: EncodedField,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let _: usize = self.header.check_output(output)?;
        let target = *self.validate_state()?;
        if !self.position.at_root()? {
            return Err(EncodeError::ExpectedFieldBoundary);
        }
        let Some(type_id) = self.position.expected_type()? else {
            return Err(EncodeError::InvalidValue);
        };
        match field {
            EncodedField::ByteArray => {
                let _: TypeId = self.require_byte_array(type_id, encoded.len())?;
            }
            EncodedField::Value => {
                walk::validate(self.metadata, type_id, encoded).map_err(encoder::walked)?;
            }
        }
        let next = self.prepare_advance()?;
        match target {
            Target::StorageKey { prefix: _, name: _, hashers: _ } => {
                self.push_storage_encoded(encoded, &next, output)
            }
            Target::Generic
            | Target::Call { pallet_index: _, call_index: _ }
            | Target::ApiParams
            | Target::ViewFunctionParams { query_id: _ } => {
                self.push_plain_encoded(encoded, &next, output)
            }
        }
    }

    /// Requires `type_id` to be an array of `len` `u8`, and returns the element type.
    fn require_byte_array(&self, type_id: TypeId, len: usize) -> Result<TypeId, EncodeError> {
        let definition = self.metadata.resolve_definition(type_id).map_err(encoder::looked_up)?;
        let TypeDef::Array { len: array_len, ty } = definition else {
            return Err(EncodeError::InvalidValue);
        };
        if cast::widen_u32_to_usize(array_len) != len {
            return Err(EncodeError::InvalidValue);
        }
        let element = self.metadata.resolve_definition(ty).map_err(encoder::looked_up)?;
        if element != TypeDef::Primitive(Primitive::U8) {
            return Err(EncodeError::InvalidValue);
        }
        Ok(ty)
    }

    /// Writes an encoded field of a value, call or parameter list.
    fn push_plain_encoded(
        &mut self,
        encoded: &[u8],
        next: &PreparedAdvance,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let required = self.header.add(self.header.cursor_offset, encoded.len())?;
        if self.header.short(required) {
            return Ok(required);
        }
        if self.header.output_len != 0 {
            let _: usize = encoder::copy_at(encoded, self.header.cursor_offset, output)?;
        }
        let _: usize = write_call_prefix(self.header, output)?;
        self.position.start(None);
        self.header.cursor_offset = required;
        self.header.final_written = required;
        self.commit_advance(next);
        Ok(required)
    }

    /// Stages and hashes an encoded storage key part.
    fn push_storage_encoded(
        &mut self,
        encoded: &[u8],
        next: &PreparedAdvance,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let raw_start =
            self.header.add(self.header.cursor_offset, self.header.staging_reserve())?;
        let required = self.header.add(raw_start, encoded.len())?;
        if self.header.short(required) {
            return Ok(required);
        }
        let field = self.prepare_storage_field(required, raw_start)?;
        if self.header.output_len != 0 {
            let _: usize = encoder::copy_at(encoded, raw_start, output)?;
            let _: usize = self.write_hashed_field(&field, raw_start, required, output)?;
        }
        self.header.field_start = raw_start;
        self.position.start(None);
        self.header.cursor_offset = required;
        self.header.final_written = field.end;
        self.commit_advance(next);
        Ok(required)
    }

    /// Writes a typed value of a value, call or parameter list.
    fn push_plain(
        &mut self,
        value: &Input<'_>,
        push: Push,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let start = self.header.cursor_offset;
        let needed = self.position.encoded_len(self.metadata, value, push)?;
        let next = if self.position.completes_after(self.metadata, push.child_count)? {
            Some(self.prepare_advance()?)
        } else {
            None
        };
        let required = self.header.add(start, needed)?;
        if self.header.short(required) {
            return Ok(required);
        }
        if self.header.output_len != 0 {
            let slot = output.get_mut(start..required).ok_or(EncodeError::LengthOverflow)?;
            let _: usize = encoder::write(value, push.child_count, slot)?;
        }
        self.position.advance(self.metadata, value, push)?;
        self.header.cursor_offset = required;
        self.header.final_written = required;
        if let Some(prepared) = next {
            self.commit_advance(&prepared);
        }
        let _: usize = write_call_prefix(self.header, output)?;
        Ok(required)
    }

    /// Stages a typed value of a storage key part, and hashes the part once it is complete.
    fn push_storage(
        &mut self,
        value: &Input<'_>,
        push: Push,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        let at_root = self.position.at_root()?;
        let reserve = if at_root { self.header.staging_reserve() } else { 0 };
        let raw_start = self.header.add(self.header.cursor_offset, reserve)?;
        let needed = self.position.encoded_len(self.metadata, value, push)?;
        let next = if self.position.completes_after(self.metadata, push.child_count)? {
            Some(self.prepare_advance()?)
        } else {
            None
        };
        let required = self.header.add(raw_start, needed)?;
        if self.header.short(required) {
            return Ok(required);
        }
        let field_start = if at_root { raw_start } else { self.header.field_start };
        let completion = match next {
            Some(prepared) => Some((prepared, self.prepare_storage_field(required, field_start)?)),
            None => None,
        };
        if self.header.output_len != 0 {
            let slot = output.get_mut(raw_start..required).ok_or(EncodeError::LengthOverflow)?;
            let _: usize = encoder::write(value, push.child_count, slot)?;
            if let Some((_, field)) = &completion {
                let _: usize = self.write_hashed_field(field, field_start, required, output)?;
            }
        }
        self.position.advance(self.metadata, value, push)?;
        if at_root {
            self.header.field_start = raw_start;
        }
        self.header.cursor_offset = required;
        if let Some((prepared, field)) = completion {
            self.header.final_written = field.end;
            self.commit_advance(&prepared);
        }
        Ok(required)
    }

    /// Prepares the move past the current field.
    fn prepare_advance(&self) -> Result<PreparedAdvance, EncodeError> {
        let Some(next_index) = self.header.field_index.checked_add(1) else {
            return Err(EncodeError::InvalidCursor);
        };
        if next_index > self.header.field_count {
            return Err(EncodeError::InvalidCursor);
        }
        if next_index == self.header.field_count {
            let type_source = TypeSource::EMPTY;
            return Ok(PreparedAdvance { field_index: next_index, type_source, type_id: None });
        }
        let mut type_source = self.header.type_source;
        let Ok(Some(next_type)) = type_source.take(self.metadata) else {
            return Err(EncodeError::InvalidCursor);
        };
        if type_source.value > self.header.max_offset {
            return Err(EncodeError::LengthOverflow);
        }
        Ok(PreparedAdvance { field_index: next_index, type_source, type_id: Some(next_type) })
    }

    /// Moves past the current field.
    const fn commit_advance(&mut self, next: &PreparedAdvance) {
        self.header.type_source = next.type_source;
        self.header.field_index = next.field_index;
        if let Some(type_id) = next.type_id {
            self.position.start(Some(type_id));
        }
    }

    /// Prepares where the staged part `field_start..cursor_end` goes once hashed.
    fn prepare_storage_field(
        &self,
        cursor_end: usize,
        field_start: usize,
    ) -> Result<StorageField, EncodeError> {
        let selected = self.header.storage_key()?;
        let start = if self.header.final_written == 0 {
            storage::PREFIX_BYTES
        } else {
            self.header.final_written
        };
        let hashers = self.metadata.byte_slice(selected.hashers).map_err(encoder::looked_up)?;
        let Some(&hasher_index) = hashers.get(cast::widen_u32_to_usize(self.header.field_index))
        else {
            return Err(EncodeError::InvalidValue);
        };
        let Some(hasher) = StorageHasher::try_from_index(hasher_index) else {
            return Err(EncodeError::InvalidCursor);
        };
        let key_len = cursor_end.saturating_sub(field_start);
        let Ok(written) = storage::hashed_key_len(hasher, key_len) else {
            return Err(EncodeError::LengthOverflow);
        };
        let end = self.header.add(start, written)?;
        Ok(StorageField { hasher, start, end })
    }

    /// Writes the prefix before the first part, then the digest of the staged part and the part
    /// itself when its hasher keeps it, and returns their end.
    fn write_hashed_field(
        &self,
        field: &StorageField,
        field_start: usize,
        cursor_end: usize,
        output: &mut [u8],
    ) -> Result<usize, EncodeError> {
        if self.header.final_written == 0 {
            let _: usize = write_storage_prefix(self.metadata, self.header, output)?;
        }
        let key_len = cursor_end.saturating_sub(field_start);
        let mut digest = [0_u8; storage::MAX_STORAGE_DIGEST_BYTES];
        let key = output.get(field_start..cursor_end).ok_or(EncodeError::Malformed)?;
        let Some(digest_len) = storage::write_digest(key, field.hasher, &mut digest) else {
            return Err(EncodeError::Malformed);
        };
        let kept = field.end.saturating_sub(field.start).saturating_sub(digest_len);
        let digest = digest.get(..digest_len).ok_or(EncodeError::Malformed)?;
        let key_end = encoder::copy_at(digest, field.start, output)?;
        if kept > key_len {
            return Err(EncodeError::Malformed);
        }
        encoder::move_down(field_start, key_end, kept, output)
    }

    /// Checks the state, including the position in the current field.
    fn validate_state(&self) -> Result<&Target, EncodeError> {
        let target = state::outer(self.metadata, self.position, self.header)?;
        let _: Option<TypeId> = self.position.validate_state(self.metadata)?;
        Ok(target)
    }
}

/// Resolves the call `call_name` of `pallet_name` into encoder fields.
pub(crate) fn call_fields(
    metadata: &MetadataView<'_, '_>,
    pallet_name: &[u8],
    call_name: &[u8],
) -> Result<Fields, EncodeError> {
    let selected = metadata.call_encoding(pallet_name, call_name).map_err(encoder::looked_up)?;
    let Some(selected) = selected else { return Err(EncodeError::UnknownCall) };
    let source =
        TypeSource::sequence(SourceKind::Field, selected.next_field_offset, selected.field_count);
    Ok(Fields { target: Target::call(selected), source, count: selected.field_count })
}

/// Resolves the storage entry `entry_name` of `pallet_name` into encoder fields.
pub(crate) fn storage_key_fields(
    metadata: &MetadataView<'_, '_>,
    pallet_name: &[u8],
    entry_name: &[u8],
) -> Result<Fields, EncodeError> {
    let selected =
        metadata.storage_key_encoding(pallet_name, entry_name).map_err(encoder::looked_up)?;
    let Some(selected) = selected else { return Err(EncodeError::UnknownStorageEntry) };
    let source = source::storage_type(metadata, &selected)?;
    Ok(Fields { target: Target::storage_key(&selected), source, count: selected.field_count })
}

/// Resolves the runtime API method `method_name` of `api_name` into encoder fields.
pub(crate) fn api_params_fields(
    metadata: &MetadataView<'_, '_>,
    api_name: &[u8],
    method_name: &[u8],
) -> Result<Fields, EncodeError> {
    let params = metadata.runtime_api_params(api_name, method_name).map_err(encoder::looked_up)?;
    let Some(params) = params else { return Err(EncodeError::UnknownApiMethod) };
    let source = TypeSource::sequence(SourceKind::Parameter, params.offset, params.count);
    Ok(Fields { target: Target::ApiParams, source, count: params.count })
}

/// Resolves the view function `function_name` of `pallet_name` into encoder fields.
pub(crate) fn view_function_fields(
    metadata: &MetadataView<'_, '_>,
    pallet_name: &[u8],
    function_name: &[u8],
) -> Result<Fields, EncodeError> {
    let selected =
        metadata.view_function_encoding(pallet_name, function_name).map_err(encoder::looked_up)?;
    let Some(selected) = selected else { return Err(EncodeError::UnknownViewFunction) };
    let params = selected.params;
    let source = TypeSource::sequence(SourceKind::Parameter, params.offset, params.count);
    let target = Target::view_function_params(&selected);
    Ok(Fields { target, source, count: params.count })
}

/// Computes the initial expected type and scalar header for `fields`.
pub(crate) fn prepare_fields(
    metadata: &MetadataView<'_, '_>,
    fields: &Fields,
    output_len: usize,
    max_offset: usize,
) -> Result<(Option<TypeId>, Header), EncodeError> {
    let prefix_len = fields.target.prefix_len();
    let mut source = fields.source;
    let first = if fields.count == 0 {
        None
    } else {
        let Some(first) = source.take(metadata)? else { return Err(EncodeError::InvalidValue) };
        Some(first)
    };
    let header = Header {
        output_len,
        target: fields.target,
        type_source: source,
        field_index: 0,
        field_count: fields.count,
        cursor_offset: prefix_len,
        final_written: prefix_len,
        field_start: 0,
        max_offset,
    };
    Ok((first, header))
}

/// Writes the hashed pallet prefix and entry name.
fn write_storage_prefix(
    metadata: &MetadataView<'_, '_>,
    header: &Header,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let selected = header.storage_key()?;
    let prefix = metadata.byte_slice(selected.prefix).map_err(encoder::looked_up)?;
    let name = metadata.byte_slice(selected.name).map_err(encoder::looked_up)?;
    storage::write_hashed_key_prefix(prefix, name, output).ok_or(EncodeError::LengthOverflow)
}

/// Writes the pallet and call indexes of a call, and returns their length.
fn write_call_prefix(header: &Header, output: &mut [u8]) -> Result<usize, EncodeError> {
    let Target::Call { pallet_index, call_index } = header.target else { return Ok(0) };
    if header.output_len == 0 {
        return Ok(0);
    }
    encoder::copy_at(&[pallet_index, call_index], 0, output)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;
    use crate::decode::census;
    use crate::encoder::position;
    use crate::registry::variant::Variants;

    fn pinned_workspace() -> Vec<u8> {
        alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()]
    }

    /// Returns the first type of the pinned metadata whose definition `matches` accepts.
    fn first_type(metadata: &Metadata<'_>, matches: impl Fn(&TypeDef<'_>) -> bool) -> TypeId {
        for index in 0..metadata.type_count() {
            let ty = TypeId::new(index);
            if metadata.resolve_definition(ty).is_ok_and(|definition| matches(&definition)) {
                return ty;
            }
        }
        panic!("the pinned metadata has the type");
    }

    /// Returns whether `definition` is an indexed enum whose variant 0 exists and whose variant
    /// 1 has one field.
    fn is_option_of_one(definition: &TypeDef<'_>) -> bool {
        let TypeDef::Variant(Variants::Indexed(indexed)) = *definition else { return false };
        let some = indexed.child_types(1).unwrap_or(None);
        let none = indexed.child_types(0).unwrap_or(None);
        some.is_some_and(|ids| ids.len() == 1) && none.is_some()
    }

    /// Requires `encoder` to reject a push and report an invalid state without changing.
    fn rejects(mut encoder: EncoderCursor<'_>, value: &Scalar<'_>, output: &mut [u8]) {
        let before = encoder;
        let output_before = Vec::from(&*output);
        assert_eq!(encoder.done(), Err(EncodeError::InvalidCursor));
        assert_eq!(encoder.push_primitive(value, output), Err(EncodeError::InvalidCursor));
        assert_eq!(encoder, before);
        assert_eq!(output, output_before.as_slice());
    }

    #[test]
    fn typed_encoder_rejects_forged_frames_of_an_open_array() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let byte =
            first_type(&metadata, |definition| *definition == TypeDef::Primitive(Primitive::U8));
        let array =
            first_type(&metadata, |definition| *definition == TypeDef::Array { len: 32, ty: byte });
        let mut output = [0xA5_u8; 32];
        let mut encoder = EncoderCursor::init_type(&metadata, array, output.len());
        assert_eq!(encoder.push_array(&mut output), Ok(0));
        let mut forged = [encoder; 6];
        forged[0].position.frames[0].type_id = byte;
        forged[1].position.frames[0].next_child = 0;
        forged[2].position.frames[0].next_child = 33;
        forged[3].position.frame_count = u8::try_from(position::FRAMES + 1).unwrap();
        forged[4].position.frame_count = u8::MAX;
        forged[5].field_index = u32::MAX;
        for invalid in forged {
            rejects(invalid, &Scalar::U8(1), &mut output);
        }
        assert_eq!(output, [0xA5; 32]);
        for next_child in [2, 32] {
            let mut beyond = encoder;
            beyond.position.frames[0].next_child = next_child;
            let header = beyond.header();
            let view = beyond.metadata.view();
            let _: &Target =
                ActiveRef { metadata: &view, position: &beyond.position, header: &header }
                    .validate_state()
                    .unwrap();
        }
        let mut past = encoder;
        past.position.frames[0].next_child = 33;
        rejects(past, &Scalar::U8(17), &mut output);
    }

    #[test]
    fn typed_encoder_rejects_forged_variant_and_sequence_choices() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let byte =
            first_type(&metadata, |definition| *definition == TypeDef::Primitive(Primitive::U8));
        let bytes = first_type(&metadata, |definition| *definition == TypeDef::Sequence(byte));
        let mut output = [0xA5_u8; 5];
        let mut sequence = EncoderCursor::init_type(&metadata, bytes, output.len());
        assert_eq!(sequence.push_sequence(2, &mut output), Ok(1));
        sequence.position.frames[0].choice = 0;
        rejects(sequence, &Scalar::U8(1), &mut output);
        let option = first_type(&metadata, is_option_of_one);
        let mut option_output = [0xA5_u8; 128];
        let mut variant = EncoderCursor::init_type(&metadata, option, option_output.len());
        assert_eq!(variant.push_variant(1, &mut option_output), Ok(1));
        let mut forged = variant;
        forged.position.frames[0].choice = 256;
        let before = forged;
        assert_eq!(
            forged.push_primitive(&Scalar::U8(1), &mut option_output),
            Err(EncodeError::InvalidCursor)
        );
        assert_eq!(forged, before);
    }

    #[test]
    fn push_and_finalize_require_the_output_the_cursor_was_made_for() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let byte =
            first_type(&metadata, |definition| *definition == TypeDef::Primitive(Primitive::U8));
        let mut output = [0xA5_u8; 2];
        let mut encoder = EncoderCursor::init_type(&metadata, byte, 1);
        let before = encoder;
        assert_eq!(
            encoder.push_primitive(&Scalar::U8(1), &mut output),
            Err(EncodeError::InvalidCursor)
        );
        assert_eq!(encoder.finalize(&mut output), Err(EncodeError::InvalidCursor));
        assert_eq!(encoder, before);
        assert_eq!(output, [0xA5; 2]);
        assert_eq!(encoder.push_primitive(&Scalar::U8(1), &mut output[..1]), Ok(1));
        assert_eq!(encoder.finalize(&mut output[..1]), Ok(1));
        assert_eq!(output, [1, 0xA5]);
    }

    #[test]
    fn value_encoder_overflow_leaves_a_bounded_measurement_snapshot_unchanged() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let boolean =
            first_type(&metadata, |definition| *definition == TypeDef::Primitive(Primitive::Bool));
        for encoded in [false, true] {
            let mut encoder = EncoderCursor::init_type(&metadata, boolean, 0);
            encoder.cursor_offset = usize::MAX;
            encoder.final_written = usize::MAX;
            assert_eq!(encoder.expected_type(), Ok(Some(boolean)));
            let mut fitting = encoder;
            fitting.cursor_offset = usize::MAX - 1;
            fitting.final_written = usize::MAX - 1;
            let pushed = if encoded {
                fitting.push_encoded(&[0], &mut [])
            } else {
                fitting.push_primitive(&Scalar::Bool(false), &mut [])
            };
            assert_eq!(pushed, Ok(usize::MAX));
            assert_eq!(fitting.finalize(&mut []), Ok(usize::MAX));
            let before = encoder;
            let overflowed = if encoded {
                encoder.push_encoded(&[0], &mut [])
            } else {
                encoder.push_primitive(&Scalar::Bool(false), &mut [])
            };
            assert_eq!(overflowed, Err(EncodeError::LengthOverflow));
            assert_eq!(encoder, before);
        }
    }

    #[test]
    fn storage_encoder_rejects_inconsistent_partial_field_extents_atomically() {
        let mut work = pinned_workspace();
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let mut encoder =
            EncoderCursor::init_storage_key(&metadata, b"System", b"Account", 0).unwrap();
        let _: usize = encoder.push_composite(&mut []).unwrap();
        let _: usize = encoder.push_array(&mut []).unwrap();
        for _ in 0..31_u32 {
            let _: usize = encoder.push_primitive(&Scalar::U8(0), &mut []).unwrap();
        }
        let expected = encoder.expected_type().unwrap().unwrap();
        assert_eq!(metadata.resolve_definition(expected), Ok(TypeDef::Primitive(Primitive::U8)));
        let offset = usize::try_from(u32::MAX - 1).unwrap();
        encoder.cursor_offset = offset;
        encoder.field_start = offset - 31;
        encoder.final_written = offset;
        let before = encoder;
        assert_eq!(
            encoder.push_primitive(&Scalar::U8(0), &mut []),
            Err(EncodeError::InvalidCursor)
        );
        assert_eq!(encoder, before);
    }
}
