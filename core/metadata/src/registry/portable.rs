//! Portable types: the id, path, type parameters, definition and documentation of each type of the
//! registry.

use core::error::Error;
use core::fmt;

use crate::cast;
use crate::registry::bits::BitSequenceDef;
use crate::registry::path::Path;
use crate::registry::variant::{self, VariantIndexing, Variants};
use crate::registry::wire::{self, ViewError};
use crate::registry::{
    PortableType, Primitive, TypeDef, TypeForm, TypeId, TypeIds, TypeKind, field,
};

/// Reasons a portable type is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionError {
    /// The bytes are not a portable type.
    Malformed,
    /// The definition's kind index names no scale-info definition.
    UnknownTypeDef {
        /// The kind index.
        index: u8,
    },
}

impl fmt::Display for DefinitionError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Malformed => f.write_str("portable type is malformed"),
            Self::UnknownTypeDef { index } => {
                write!(f, "unknown type definition index {index}")
            }
        }
    }
}

impl Error for DefinitionError {}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// The id and the path of a portable type, which precede its definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortableTypeHeader<'bytes> {
    /// The id the type declares, which is not yet checked against the registry.
    pub type_id: TypeId,
    /// The path of the type.
    pub path: Path<'bytes>,
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// A decoded definition with the counts the workspace sizes from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DecodedDefinition<'bytes> {
    /// The definition.
    type_def: TypeDef<'bytes>,
    /// Most names its scope checks at once: its fields, or its variants and the fields of one.
    maximum_names: usize,
    /// Fields of all its variants together.
    variant_fields: usize,
}

impl<'bytes> DecodedDefinition<'bytes> {
    /// Returns the definition.
    pub(crate) const fn type_def(&self) -> TypeDef<'bytes> {
        self.type_def
    }

    /// Returns the most names its scope checks at once.
    pub(crate) const fn maximum_names(&self) -> usize {
        self.maximum_names
    }

    /// Returns the fields of all its variants together.
    pub(crate) const fn variant_fields(&self) -> usize {
        self.variant_fields
    }

    /// The definition `type_def`, which checks no names and has no variant fields.
    const fn plain(type_def: &TypeDef<'bytes>) -> Self {
        Self { type_def: *type_def, maximum_names: 0, variant_fields: 0 }
    }
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes the id and the path of a portable type.
pub fn decode_header(input: &[u8]) -> Result<(PortableTypeHeader<'_>, &[u8]), ViewError> {
    let (id, rest) = wire::compact_u32(input)?;
    let (path, rest) = Path::decode(rest, ())?;
    Ok((PortableTypeHeader { type_id: TypeId::new(id), path }, rest))
}

/// Decodes the id and skips the path of a portable type whose UTF-8 was already validated in pass 1.
pub(crate) fn decode_header_unchecked(input: &[u8]) -> Result<(TypeId, &[u8]), ViewError> {
    let (id, rest) = wire::compact_u32(input)?;
    let rest = wire::skip_strings_unchecked(rest)?;
    Ok((TypeId::new(id), rest))
}

/// Skips the type parameters whose UTF-8 was already validated in pass 1.
pub(crate) fn skip_type_params_unchecked(
    input: &[u8],
    type_count: u32,
) -> Result<&[u8], ViewError> {
    let (count, mut rest) = wire::length(input)?;
    for _ in 0..count {
        (_, rest) = wire::bytes(rest)?;
        let (present, after) = wire::boolean(rest)?;
        rest = after;
        if present {
            (_, rest) = wire::type_id(rest, type_count)?;
        }
    }
    Ok(rest)
}

/// Decodes a portable type for secondary zero-row passes after pass 1 already validated UTF-8.
pub(crate) fn decode_portable_type_unchecked(
    input: &[u8],
    type_count: u32,
) -> Result<(TypeId, TypeDef<'_>, &[u8]), DefinitionError> {
    let Ok((type_id, rest)) = decode_header_unchecked(input) else {
        return Err(DefinitionError::Malformed);
    };
    let Ok(rest) = skip_type_params_unchecked(rest, type_count) else {
        return Err(DefinitionError::Malformed);
    };
    let Ok((index, rest)) = wire::byte(rest) else { return Err(DefinitionError::Malformed) };
    let Some(kind) = TypeKind::try_from_index(index) else {
        return Err(DefinitionError::UnknownTypeDef { index });
    };
    let Ok((type_def, rest)) = decode_kind_unchecked(kind, rest, type_count) else {
        return Err(DefinitionError::Malformed);
    };
    let Ok(rest) = wire::skip_strings_unchecked(rest) else {
        return Err(DefinitionError::Malformed);
    };
    Ok((type_id, type_def, rest))
}

/// Decodes one definition body without re-validating UTF-8 already checked in pass 1.
fn decode_kind_unchecked(
    kind: TypeKind,
    input: &[u8],
    type_count: u32,
) -> Result<(TypeDef<'_>, &[u8]), ViewError> {
    match kind {
        TypeKind::Composite => {
            let (count, start) = wire::length(input)?;
            let mut rest = start;
            for _ in 0..count {
                (_, rest) = field::decode_unchecked(rest, type_count)?;
            }
            let Some(bytes) = start.get(..wire::consumed(start, rest)) else {
                return Err(ViewError::Malformed);
            };
            Ok((
                TypeDef::Composite(field::Fields::from_parts(
                    count,
                    bytes,
                    TypeForm::Registry(type_count),
                )),
                rest,
            ))
        }
        TypeKind::Variant => {
            let (variants, rest) = variant::decode_variants_unchecked(input, type_count)?;
            Ok((TypeDef::Variant(Variants::Wire(variants)), rest))
        }
        TypeKind::Sequence => {
            let (ty, rest) = wire::type_id(input, type_count)?;
            Ok((TypeDef::Sequence(ty), rest))
        }
        TypeKind::Array => {
            let (len, rest) = wire::word(input)?;
            let (ty, rest) = wire::type_id(rest, type_count)?;
            Ok((TypeDef::Array { len, ty }, rest))
        }
        TypeKind::Tuple => {
            let (items, rest) = TypeIds::decode(input, TypeForm::Registry(type_count))?;
            Ok((TypeDef::Tuple(items), rest))
        }
        TypeKind::Primitive => {
            let (index, rest) = wire::byte(input)?;
            let Some(primitive) = Primitive::try_from_index(index) else {
                return Err(ViewError::Malformed);
            };
            Ok((TypeDef::Primitive(primitive), rest))
        }
        TypeKind::Compact => {
            let (ty, rest) = wire::type_id(input, type_count)?;
            Ok((TypeDef::Compact(ty), rest))
        }
        TypeKind::BitSequence => {
            let (store_type, rest) = wire::type_id(input, type_count)?;
            let (order_type, rest) = wire::type_id(rest, type_count)?;
            Ok((TypeDef::BitSequence(BitSequenceDef { store_type, order_type }), rest))
        }
    }
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a whole portable type of a registry of `type_count` types.
pub fn decode_portable_type(
    input: &[u8],
    type_count: u32,
) -> Result<(PortableType<'_>, &[u8]), DefinitionError> {
    let Ok((header, rest)) = decode_header(input) else { return Err(DefinitionError::Malformed) };
    let (decoded, rest) = decode_portable_definition(rest, type_count)?;
    Ok((
        PortableType { type_id: header.type_id, path: header.path, type_def: decoded.type_def() },
        rest,
    ))
}

/// Decodes the type parameters, the definition and the documentation that follow a header.
pub(crate) fn decode_portable_definition(
    input: &[u8],
    type_count: u32,
) -> Result<(DecodedDefinition<'_>, &[u8]), DefinitionError> {
    let Ok(rest) = skip_type_params(input, type_count) else {
        return Err(DefinitionError::Malformed);
    };
    let (decoded, rest) = decode_type_def(rest, type_count, None)?;
    let Ok(rest) = wire::skip_strings(rest) else { return Err(DefinitionError::Malformed) };
    Ok((decoded, rest))
}

/// Skips the type parameters: each a name and an optional type.
pub(crate) fn skip_type_params(input: &[u8], type_count: u32) -> Result<&[u8], ViewError> {
    let (count, mut rest) = wire::length(input)?;
    for _ in 0..count {
        (_, rest) = wire::text(rest)?;
        let (present, after) = wire::boolean(rest)?;
        rest = after;
        if present {
            (_, rest) = wire::type_id(rest, type_count)?;
        }
    }
    Ok(rest)
}

/// Decodes one definition. With indexing, it also checks its names and writes its variant
/// records.
pub(crate) fn decode_type_def<'input>(
    input: &'input [u8],
    type_count: u32,
    indexing: Option<VariantIndexing<'_, '_, '_>>,
) -> Result<(DecodedDefinition<'input>, &'input [u8]), DefinitionError> {
    let Ok((index, rest)) = wire::byte(input) else { return Err(DefinitionError::Malformed) };
    let Some(kind) = TypeKind::try_from_index(index) else {
        return Err(DefinitionError::UnknownTypeDef { index });
    };
    let Ok(decoded) = decode_kind(kind, rest, type_count, indexing) else {
        return Err(DefinitionError::Malformed);
    };
    Ok(decoded)
}

/// Decodes the body of a definition of `kind`.
fn decode_kind<'input>(
    kind: TypeKind,
    input: &'input [u8],
    type_count: u32,
    indexing: Option<VariantIndexing<'_, '_, '_>>,
) -> Result<(DecodedDefinition<'input>, &'input [u8]), ViewError> {
    match kind {
        TypeKind::Composite => {
            let names = indexing.map(|indexing| indexing.names);
            let (fields, rest) = field::decode_fields(input, type_count, names)?;
            let maximum_names = cast::widen_u32_to_usize(fields.len());
            let type_def = TypeDef::Composite(fields);
            Ok((DecodedDefinition { type_def, maximum_names, variant_fields: 0 }, rest))
        }
        TypeKind::Variant => decode_variant_kind(input, type_count, indexing),
        TypeKind::Sequence => {
            let (ty, rest) = wire::type_id(input, type_count)?;
            Ok((DecodedDefinition::plain(&TypeDef::Sequence(ty)), rest))
        }
        TypeKind::Array => {
            let (len, rest) = wire::word(input)?;
            let (ty, rest) = wire::type_id(rest, type_count)?;
            Ok((DecodedDefinition::plain(&TypeDef::Array { len, ty }), rest))
        }
        TypeKind::Tuple => {
            let (items, rest) = TypeIds::decode(input, TypeForm::Registry(type_count))?;
            Ok((DecodedDefinition::plain(&TypeDef::Tuple(items)), rest))
        }
        TypeKind::Primitive => {
            let (index, rest) = wire::byte(input)?;
            let Some(primitive) = Primitive::try_from_index(index) else {
                return Err(ViewError::Malformed);
            };
            Ok((DecodedDefinition::plain(&TypeDef::Primitive(primitive)), rest))
        }
        TypeKind::Compact => {
            let (ty, rest) = wire::type_id(input, type_count)?;
            Ok((DecodedDefinition::plain(&TypeDef::Compact(ty)), rest))
        }
        TypeKind::BitSequence => {
            let (store_type, rest) = wire::type_id(input, type_count)?;
            let (order_type, rest) = wire::type_id(rest, type_count)?;
            Ok((
                DecodedDefinition::plain(&TypeDef::BitSequence(BitSequenceDef {
                    store_type,
                    order_type,
                })),
                rest,
            ))
        }
    }
}

/// Decodes the body of a variant definition.
fn decode_variant_kind<'input>(
    input: &'input [u8],
    type_count: u32,
    indexing: Option<VariantIndexing<'_, '_, '_>>,
) -> Result<(DecodedDefinition<'input>, &'input [u8]), ViewError> {
    let (decoded, rest) = variant::decode_variants(input, type_count, indexing)?;
    let variants = cast::widen_u32_to_usize(decoded.variants().len());
    let fields = cast::widen_u32_to_usize(decoded.maximum_field_count());
    let Some(maximum_names) = variants.checked_add(fields) else {
        return Err(ViewError::Malformed);
    };
    let type_def = TypeDef::Variant(Variants::Wire(decoded.variants()));
    let variant_fields = decoded.field_count();
    Ok((DecodedDefinition { type_def, maximum_names, variant_fields }, rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::name::{self, NameScratch};

    /// Bytes a test writes at most.
    const CAPACITY: usize = 128;

    /// Writes test encodings whose lengths fit a one-byte compact.
    #[derive(Clone, Copy)]
    struct Writer {
        bytes: [u8; CAPACITY],
        len: usize,
    }

    impl Writer {
        const EMPTY: Self = Self { bytes: [0; CAPACITY], len: 0 };

        fn byte(mut self, byte: u8) -> Self {
            self.bytes[self.len] = byte;
            self.len = self.len.saturating_add(1);
            self
        }

        fn length(self, len: usize) -> Self {
            self.byte(u8::try_from(len.saturating_mul(4)).unwrap())
        }

        fn text(self, text: &[u8]) -> Self {
            let mut writer = self.length(text.len());
            for &byte in text {
                writer = writer.byte(byte);
            }
            writer
        }

        fn texts(self, texts: &[&[u8]]) -> Self {
            let mut writer = self.length(texts.len());
            for text in texts {
                writer = writer.text(text);
            }
            writer
        }

        fn fields(self, names: &[Option<&[u8]>]) -> Self {
            let mut writer = self.length(names.len());
            for name in names {
                writer = match name {
                    Some(name) => writer.byte(1).text(name),
                    None => writer.byte(0),
                };
                writer = writer.length(0).byte(0).texts(&[]);
            }
            writer
        }

        fn portable_with_fields(self, kind: TypeKind, names: &[Option<&[u8]>]) -> Self {
            let writer = self.length(0).texts(&[]).length(0);
            let writer = if kind == TypeKind::Composite {
                writer.byte(0).fields(names)
            } else {
                let only = writer.byte(1).length(1).text(b"Only");
                only.fields(names).byte(0).texts(&[])
            };
            writer.texts(&[])
        }

        fn written(&self) -> &[u8] {
            &self.bytes[..self.len]
        }
    }

    fn rejected(_failure: ViewError) -> DefinitionError {
        DefinitionError::Malformed
    }

    fn every_truncation_is_rejected(writer: &Writer) -> bool {
        for length in 0..writer.len {
            let truncated = &writer.written()[..length];
            if validate_portable(truncated) != Err(DefinitionError::Malformed) {
                return false;
            }
        }
        true
    }

    fn validate_portable(bytes: &[u8]) -> Result<TypeDef<'_>, DefinitionError> {
        let (_, rest) = decode_header(bytes).map_err(rejected)?;
        let rest = skip_type_params(rest, 1).map_err(rejected)?;
        let mut refs = [[0_u8; name::NAME_REF_BYTES]; 3];
        let mut names = NameScratch::new(bytes, &mut refs);
        let mut records = [[0_u8; variant::VARIANT_RECORD_BYTES]; 2];
        let indexing = VariantIndexing { names: &mut names, records: &mut records };
        let (decoded, rest) = decode_type_def(rest, 1, Some(indexing))?;
        let rest = wire::skip_strings(rest).map_err(rejected)?;
        if !rest.is_empty() {
            return Err(DefinitionError::Malformed);
        }
        Ok(decoded.type_def())
    }

    #[test]
    fn a_documented_variant_keeps_its_field_names() {
        let writer = Writer::EMPTY.length(1).text(b"Variant").length(1).byte(1).text(b"netuid");
        let writer = writer.length(5).byte(1).text(b"NetUid").texts(&[b"field doc"]);
        let writer = writer.byte(2).texts(&[b"variant doc"]);
        let (decoded, rest) = variant::decode_variants(writer.written(), 6, None).unwrap();
        assert_eq!(rest, &[]);
        let variant = decoded.variants().iter().next().unwrap().unwrap();
        let mut fields = variant.fields.iter();
        assert_eq!(fields.next().unwrap().unwrap().name, Some(&b"netuid"[..]));
        assert_eq!(fields.next(), None);
    }

    #[test]
    fn portable_types_preserve_names_and_reject_invalid_fields() {
        let named: [Option<&[u8]>; 2] = [Some(b"left"), Some(b"right")];
        let unnamed: [Option<&[u8]>; 2] = [None, None];
        let mixed: [Option<&[u8]>; 2] = [Some(b"named"), None];
        let duplicate: [Option<&[u8]>; 2] = [Some(b"same"), Some(b"same")];
        for kind in [TypeKind::Composite, TypeKind::Variant] {
            for names in [named, unnamed] {
                let writer = Writer::EMPTY.portable_with_fields(kind, &names);
                assert_eq!(validate_portable(writer.written()).unwrap().kind(), kind);
                let named_composite = kind == TypeKind::Composite && names[0].is_some();
                assert!(!named_composite || every_truncation_is_rejected(&writer));
            }
            for names in [mixed, duplicate] {
                let writer = Writer::EMPTY.portable_with_fields(kind, &names);
                let (_, rest) = decode_portable_type(writer.written(), 1).unwrap();
                assert_eq!(rest, &[]);
                assert_eq!(validate_portable(writer.written()), Err(DefinitionError::Malformed));
            }
        }
    }

    #[test]
    fn variants_with_a_duplicate_index_or_name_are_rejected_only_when_indexed() {
        for duplicate_name in [false, true] {
            let writer = Writer::EMPTY.length(0).texts(&[b"Choice"]).length(0).byte(1).length(2);
            let writer = writer.text(b"First").length(0).byte(0).texts(&[]);
            let second: &[u8] = if duplicate_name { b"First" } else { b"Second" };
            let index = u8::from(duplicate_name);
            let writer = writer.text(second).length(0).byte(index).texts(&[]).texts(&[]);
            let (portable, rest) = decode_portable_type(writer.written(), 1).unwrap();
            assert_eq!(rest, &[]);
            assert_eq!(portable.type_id, TypeId::new(0));
            assert_eq!(validate_portable(writer.written()), Err(DefinitionError::Malformed));
        }
    }

    #[test]
    fn a_truncated_type_a_char_primitive_and_an_invalid_path_decode_as_upstream() {
        let header = Writer::EMPTY.length(0).texts(&[]).length(0);
        let sequence = header.byte(2).length(1).texts(&[]);
        assert_eq!(decode_portable_type(sequence.written(), 1), Err(DefinitionError::Malformed));
        let char_type = header.byte(5).byte(1).texts(&[]);
        let (portable, rest) = decode_portable_type(char_type.written(), 1).unwrap();
        assert_eq!(portable.type_def, TypeDef::Primitive(Primitive::Char));
        assert_eq!(rest, &[]);
        let invalid_path = Writer::EMPTY.length(0).length(1).text(&[0xFF]).length(0);
        let invalid_path = invalid_path.byte(5).byte(3).texts(&[]);
        assert_eq!(
            decode_portable_type(invalid_path.written(), 1),
            Err(DefinitionError::Malformed)
        );
    }

    #[test]
    fn portable_definition_decoder_rejects_unknown_wire_tags() {
        assert_eq!(
            decode_type_def(&[0xFF], 1, None),
            Err(DefinitionError::UnknownTypeDef { index: 0xFF })
        );
        assert_eq!(
            decode_type_def(&[8], 1, None),
            Err(DefinitionError::UnknownTypeDef { index: 8 })
        );
        assert_eq!(decode_type_def(&[5, 0xFF], 1, None), Err(DefinitionError::Malformed));
        assert_eq!(decode_type_def(&[5, 15], 1, None), Err(DefinitionError::Malformed));
    }

    #[test]
    fn all_metadata_v16_definitions_decode_from_one_wire_model() {
        let cases: [(TypeKind, &[u8]); 8] = [
            (TypeKind::Composite, &[0, 0, 0]),
            (TypeKind::Variant, &[1, 0, 0]),
            (TypeKind::Sequence, &[2, 0, 0]),
            (TypeKind::Array, &[3, 0, 0, 0, 0, 0, 0]),
            (TypeKind::Tuple, &[4, 0, 0]),
            (TypeKind::Primitive, &[5, 1, 0]),
            (TypeKind::Compact, &[6, 0, 0]),
            (TypeKind::BitSequence, &[7, 0, 0, 0]),
        ];
        for (kind, definition) in cases {
            let mut writer = Writer::EMPTY.byte(0).byte(0).byte(0);
            for &byte in definition {
                writer = writer.byte(byte);
            }
            let encoded = writer.written();
            let (portable, rest) = decode_portable_type(encoded, 1).unwrap();
            assert_eq!(portable.type_def.kind(), kind);
            assert_eq!(rest, &[]);
            for length in 0..encoded.len() {
                assert_eq!(
                    decode_portable_type(&encoded[..length], 1),
                    Err(DefinitionError::Malformed)
                );
            }
        }
        let maximum_array = [0_u8, 0, 0, 3, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0];
        let (portable, _) = decode_portable_type(&maximum_array, 1).unwrap();
        assert_eq!(portable.type_def, TypeDef::Array { len: u32::MAX, ty: TypeId::new(0) });
    }

    #[test]
    fn bit_sequence_metadata_v16_definition_rejects_every_truncation() {
        let encoded = [0_u8, 0, 0, 7, 4, 8, 0];
        let (portable, rest) = decode_portable_type(&encoded, 3).unwrap();
        let expected = BitSequenceDef { store_type: TypeId::new(1), order_type: TypeId::new(2) };
        assert_eq!(portable.type_def, TypeDef::BitSequence(expected));
        assert_eq!(rest, &[]);
        for length in 0..encoded.len() {
            assert_eq!(
                decode_portable_type(&encoded[..length], 3),
                Err(DefinitionError::Malformed)
            );
        }
        let mut invalid = encoded;
        invalid[4] = 12;
        assert_eq!(decode_portable_type(&invalid, 3), Err(DefinitionError::Malformed));
    }
}
