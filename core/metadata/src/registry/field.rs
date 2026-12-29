//! Fields of a composite or of a variant: an optional name, a type and an optional type name.

use crate::decode::table::{self, TypeChild};
use crate::registry::name::NameScratch;
use crate::registry::reference::{self, TypeRef};
use crate::registry::sequence::{Counted, Element};
use crate::registry::wire::{self, ViewError};
use crate::registry::{TypeForm, TypeId};

/// The fields of one composite or variant, read in place.
pub type Fields<'bytes> = Counted<'bytes, Field<'bytes>>;

/// One field: its name, its type and the name of its type in the source, without its
/// documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field<'bytes> {
    /// Name of the field; absent in a tuple-like composite.
    pub name: Option<&'bytes [u8]>,
    /// Type of the field.
    pub ty: TypeId,
    /// Name of the type in the source, when the metadata records it.
    pub type_name: Option<&'bytes [u8]>,
}

impl<'bytes> Element<'bytes> for Field<'bytes> {
    type Context = TypeForm;
    type Error = ViewError;
    const MALFORMED: ViewError = ViewError::Malformed;

    // laws: unverified -- decodes SCALE boolean via foreign bittensor_scale function
    fn decode(input: &'bytes [u8], context: TypeForm) -> Result<(Self, &'bytes [u8]), ViewError> {
        match context {
            TypeForm::Registry(type_count) => {
                let (field, rest) = decode_identity(input, type_count)?;
                Ok((field, wire::skip_strings(rest)?))
            }
            TypeForm::Proof(synthetic_start) => decode_proof(input, synthetic_start),
        }
    }
}

/// A field of an RFC-0078 proof as the wire holds it: a name, a type reference and a type name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProofField<'bytes> {
    /// Name of the field.
    pub name: Option<&'bytes [u8]>,
    /// Reference to the type of the field.
    pub ty: TypeRef,
    /// Name of the type in the source.
    pub type_name: Option<&'bytes [u8]>,
}

// laws: unverified -- decodes SCALE boolean via foreign bittensor_scale function
/// Decodes a field of an RFC-0078 proof, without documentation.
pub fn decode_proof_reference(input: &[u8]) -> Result<(ProofField<'_>, &[u8]), ViewError> {
    let (name, rest) = optional_text(input)?;
    let (ty, rest) = reference::decode(rest)?;
    let (type_name, rest) = optional_text(rest)?;
    Ok((ProofField { name, ty, type_name }, rest))
}

// laws: unverified -- decodes SCALE boolean via foreign bittensor_scale function
/// Decodes a field of an RFC-0078 proof whose synthetic types start at `synthetic_start`.
pub fn decode_proof(input: &[u8], synthetic_start: u32) -> Result<(Field<'_>, &[u8]), ViewError> {
    let (field, rest) = decode_proof_reference(input)?;
    let ty = field.ty.type_id(synthetic_start)?;
    Ok((Field { name: field.name, ty, type_name: field.type_name }, rest))
}

/// Decodes a field of an already-verified RFC-0078 proof without re-validating field or type name
/// UTF-8.
// reason: keeps proof-field decoding out of `CursorMut::child_at`, saving 32 B peak stack on
// Cortex-M33.
#[inline(never)]
pub(crate) fn decode_proof_unchecked(
    input: &[u8],
    synthetic_start: u32,
) -> Result<(Field<'_>, &[u8]), ViewError> {
    let (name, rest) = optional_bytes(input)?;
    let (ty, rest) = reference::decode(rest)?;
    let (type_name, rest) = optional_bytes(rest)?;
    let ty = ty.type_id(synthetic_start)?;
    Ok((Field { name, ty, type_name }, rest))
}

/// Decodes the name, type and type name of a field, and returns them with the documentation
/// that follows.
fn decode_identity(input: &[u8], type_count: u32) -> Result<(Field<'_>, &[u8]), ViewError> {
    let (name, rest) = optional_text(input)?;
    let (ty, rest) = wire::type_id(rest, type_count)?;
    let (type_name, rest) = optional_text(rest)?;
    Ok((Field { name, ty, type_name }, rest))
}

/// Reads an optional UTF-8 string.
fn optional_text(input: &[u8]) -> Result<(Option<&[u8]>, &[u8]), ViewError> {
    let (present, rest) = wire::boolean(input)?;
    if !present {
        return Ok((None, rest));
    }
    let (text, rest) = wire::text(rest)?;
    Ok((Some(text), rest))
}

/// Reads an optional length-prefixed string whose UTF-8 was already validated in pass 1.
fn optional_bytes(input: &[u8]) -> Result<(Option<&[u8]>, &[u8]), ViewError> {
    let (present, rest) = wire::boolean(input)?;
    if !present {
        return Ok((None, rest));
    }
    let (text, rest) = wire::bytes(rest)?;
    Ok((Some(text), rest))
}

/// An optional string decoded in pass 2 together with its compact-prefix offset in metadata.
struct OptionalName<'input> {
    /// Raw string bytes when present.
    bytes: Option<&'input [u8]>,
    /// Offset of the compact length prefix in metadata, or [`table::NO_NAME`].
    prefix_offset: u32,
}

/// Reads an optional length-prefixed string during pass 2, returning its bytes and the offset of
/// its compact length prefix in `metadata` (or [`table::NO_NAME`] when absent).
fn optional_bytes_with_offset<'input>(
    metadata: &[u8],
    input: &'input [u8],
) -> Result<(OptionalName<'input>, &'input [u8]), ViewError> {
    let (present, after_flag) = wire::boolean(input)?;
    if !present {
        return Ok((OptionalName { bytes: None, prefix_offset: table::NO_NAME }, after_flag));
    }
    let prefix_offset = wire::offset_in(metadata, after_flag.get(..0).unwrap_or(&[]))?;
    let Ok(prefix_offset) = u32::try_from(prefix_offset) else {
        return Err(ViewError::Malformed);
    };
    if prefix_offset == table::NO_NAME {
        return Err(ViewError::Malformed);
    }
    let (text, rest) = wire::bytes(after_flag)?;
    Ok((OptionalName { bytes: Some(text), prefix_offset }, rest))
}

/// Decodes a field whose UTF-8 was already validated in pass 1.
pub(crate) fn decode_unchecked(
    input: &[u8],
    type_count: u32,
) -> Result<(Field<'_>, &[u8]), ViewError> {
    let (name, rest) = optional_bytes(input)?;
    let (ty, rest) = wire::type_id(rest, type_count)?;
    let (type_name, rest) = optional_bytes(rest)?;
    let rest = wire::skip_strings_unchecked(rest)?;
    Ok((Field { name, ty, type_name }, rest))
}

/// Decodes a field sequence during pass 2 (UTF-8 already verified in pass 1), checking
/// all-named/all-unnamed and distinct names, and optionally writing [`TypeChild`] records
/// directly into `children` in the same pass.
pub(crate) fn decode_fields_for_fill<'input>(
    input: &'input [u8],
    type_count: u32,
    names: &mut NameScratch<'_, '_>,
    mut children: Option<(&mut [[u8; table::TYPE_CHILD_BYTES]], &mut usize)>,
) -> Result<(Fields<'input>, &'input [u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    let metadata = names.bytes();
    names.reset();
    let mut all_named = None;
    let mut rest = start;
    for _ in 0..count {
        let (name, after_name) = optional_bytes_with_offset(metadata, rest)?;
        let (ty, after_ty) = wire::type_id(after_name, type_count)?;
        let (type_name, after_type_name) = optional_bytes_with_offset(metadata, after_ty)?;
        rest = wire::skip_strings_unchecked(after_type_name)?;
        let has_name = name.bytes.is_some();
        if *all_named.get_or_insert(has_name) != has_name {
            return Err(ViewError::Malformed);
        }
        if let Some(field_name) = name.bytes {
            names.add(field_name)?;
        }
        if let Some((records, written)) = children.as_mut() {
            let Some(slot) = records.get_mut(**written) else { return Err(ViewError::Malformed) };
            *slot = TypeChild {
                type_id: ty.get(),
                name_offset: name.prefix_offset,
                type_name_offset: type_name.prefix_offset,
            }
            .to_wire();
            **written = written.saturating_add(1);
        }
    }
    names.finish()?;
    let Some(bytes) = start.get(..wire::consumed(start, rest)) else {
        return Err(ViewError::Malformed);
    };
    Ok((Fields::from_parts(count, bytes, TypeForm::Registry(type_count)), rest))
}

// laws: unverified -- decodes SCALE boolean via foreign bittensor_scale function
/// Decodes a field whose documentation is discarded by its declared lengths alone, without
/// checking that it is UTF-8.
pub fn decode_cursor(input: &[u8], type_count: u32) -> Result<(Field<'_>, &[u8]), ViewError> {
    let (field, rest) = decode_identity(input, type_count)?;
    let rest = wire::skip_strings_unchecked(rest)?;
    Ok((field, rest))
}

/// Decodes a field sequence whose UTF-8 documentation was already validated when metadata opened.
pub(crate) fn decode_fields_unchecked(
    input: &[u8],
    type_count: u32,
) -> Result<(Fields<'_>, &[u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    let mut rest = start;
    for _ in 0..count {
        (_, rest) = decode_unchecked(rest, type_count)?;
    }
    let Some(bytes) = start.get(..wire::consumed(start, rest)) else {
        return Err(ViewError::Malformed);
    };
    Ok((Fields::from_parts(count, bytes, TypeForm::Registry(type_count)), rest))
}

/// Decodes a field sequence. With scratch for names, it also requires the fields to be all named
/// or all unnamed, and the names to be distinct.
// reason: inline with the name checks split out, so that a reader passing no scratch links none
// of them: Cortex-M33 module/runtime 147,263 -> 145,015 bytes. Either half alone saves nothing.
#[inline]
pub(crate) fn decode_fields<'input>(
    input: &'input [u8],
    type_count: u32,
    names: Option<&mut NameScratch<'_, '_>>,
) -> Result<(Fields<'input>, &'input [u8]), ViewError> {
    let form = TypeForm::Registry(type_count);
    match names {
        None => Fields::decode(input, form),
        Some(names) => decode_named_fields(input, form, names),
    }
}

/// Decodes a field sequence whose fields are all named or all unnamed, with distinct names.
fn decode_named_fields<'input>(
    input: &'input [u8],
    form: TypeForm,
    names: &mut NameScratch<'_, '_>,
) -> Result<(Fields<'input>, &'input [u8]), ViewError> {
    let (count, start) = wire::length(input)?;
    names.reset();
    let mut all_named = None;
    let mut rest = start;
    for _ in 0..count {
        let (field, after) = Field::decode(rest, form)?;
        rest = after;
        let has_name = field.name.is_some();
        if *all_named.get_or_insert(has_name) != has_name {
            return Err(ViewError::Malformed);
        }
        if let Some(name) = field.name {
            names.add(name)?;
        }
    }
    names.finish()?;
    let Some(bytes) = start.get(..wire::consumed(start, rest)) else {
        return Err(ViewError::Malformed);
    };
    Ok((Fields::from_parts(count, bytes, form), rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_fields_retain_identity_and_bounded_discard_the_rest() {
        let named = [1_u8, 12, b'f', b'o', b'o', 0, 1, 4, b'T', 4, 8, 0xFE, 0xFD];
        assert_eq!(Field::decode(&named, TypeForm::Registry(1)), Err(ViewError::Malformed));
        let (field, rest) = decode_cursor(&named, 1).unwrap();
        assert_eq!(field.name, Some(&b"foo"[..]));
        assert_eq!(field.type_name, Some(&b"T"[..]));
        assert_eq!(field.ty, TypeId::new(0));
        assert_eq!(rest, &[]);

        let (unnamed, _) = decode_cursor(&[0, 0, 0, 0], 1).unwrap();
        assert_eq!(unnamed.name, None);
        assert_eq!(unnamed.type_name, None);
        assert_eq!(unnamed.ty, TypeId::new(0));

        let (empty, _) = decode_cursor(&[0, 0, 1, 0, 0], 1).unwrap();
        assert_eq!(empty.type_name, Some(&[][..]));

        assert_eq!(decode_cursor(&[0, 0, 1, 8, 0], 1), Err(ViewError::Malformed));
        assert_eq!(decode_cursor(&[0, 0, 0, 4, 8, 0], 1), Err(ViewError::Malformed));
        assert_eq!(decode_cursor(&[0, 4, 0, 0], 1), Err(ViewError::Malformed));
    }

    #[test]
    fn metadata_fixed_readers_reject_oversized_field_documentation() {
        for length in [0xFFFF_FFFA_u32, 0xFFFF_FFFB, 0xFFFF_FFFE, 0xFFFF_FFFF] {
            let [l0, l1, l2, l3] = length.to_le_bytes();
            let encoded = [0_u8, 0, 0, 4, 3, l0, l1, l2, l3];
            assert_eq!(decode_cursor(&encoded, 1), Err(ViewError::Malformed));
        }
    }

    #[test]
    fn named_fields_must_be_distinct_and_all_named_or_all_unnamed() {
        let mixed = [8_u8, 1, 4, b'a', 0, 0, 0, 0, 0, 0, 0];
        let mut refs = [[0_u8; 12]; 2];
        let mut names = NameScratch::new(&mixed, &mut refs);
        assert_eq!(decode_fields(&mixed, 1, Some(&mut names)), Err(ViewError::Malformed));
        let (fields, rest) = decode_fields(&mixed, 1, None).unwrap();
        assert_eq!(fields.len(), 2);
        assert_eq!(rest, &[]);

        let duplicate = [8_u8, 1, 4, b'a', 0, 0, 0, 1, 4, b'a', 0, 0, 0];
        let mut duplicate_names = NameScratch::new(&duplicate, &mut refs);
        assert_eq!(
            decode_fields(&duplicate, 1, Some(&mut duplicate_names)),
            Err(ViewError::Malformed)
        );
    }
}
