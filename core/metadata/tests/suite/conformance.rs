//! Trait conformance for public error types and standard value carriers.

use core::error::Error;
use core::fmt::Display;
use core::hash::Hash;

use bittensor_metadata::cursor::CursorError;
use bittensor_metadata::cursor::path::PathCursor;
use bittensor_metadata::decode::census::SizeError;
use bittensor_metadata::decode::encoding::{ByteSliceRef, ParameterTypeSequenceRef};
use bittensor_metadata::decode::header::{HeaderError, Version};
use bittensor_metadata::decode::pallet::{StorageEntryModifier, StorageHasher};
use bittensor_metadata::decode::{
    DecodeError, ExtensionsError, FixedSizeError, ItemError, OpenError, QueryError, Scope,
    VariantError,
};
use bittensor_metadata::depth::{Depth, DepthError};
use bittensor_metadata::encoder::EncodeError;
use bittensor_metadata::proof::parts::{ExtensionBounds, ExtensionPart};
use bittensor_metadata::proof::verified::ProofSpan;
use bittensor_metadata::proof::{GenerateError, ProofError};
use bittensor_metadata::query::PrimitiveError;
use bittensor_metadata::registry::bits::{BitOrder, BitSequenceDef, BitSequenceFormat, BitStore};
use bittensor_metadata::registry::portable::DefinitionError;
use bittensor_metadata::registry::reference::TypeRef;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeForm, TypeId, TypeKind};
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::storage::{Extent, KeyDecodeError, KeySizeError};
use bittensor_metadata::trie::{IndexError, TrieError};
use bittensor_metadata::value::{ChildrenError, Compact, CompactKind, IndexedChildren, WalkError};

/// Checks `Display` formatting rules and verifies `Error::source()` is absent for `error`.
fn check_leaf_error<E: Error + Display>(error: &E) {
    let text = format!("{error}");
    assert!(!text.is_empty(), "empty Display output");
    assert!(!text.ends_with('.'), "trailing period in Display: {text}");
    assert!(error.source().is_none(), "unexpected source for {text}");
}

/// Checks `Display` formatting rules and verifies `Error::source()` is present for `error`.
fn check_wrapping_error<E: Error + Display>(error: &E) {
    let text = format!("{error}");
    assert!(!text.is_empty(), "empty Display output");
    assert!(!text.ends_with('.'), "trailing period in Display: {text}");
    assert!(error.source().is_some(), "missing source for {text}");
}

/// Asserts that `T` implements the standard value traits.
fn check_value<T: Copy + Eq + Ord + Hash>() {}

#[test]
fn decode_and_registry_error_enums_implement_display_and_error() {
    check_leaf_error(&HeaderError::InvalidMagic);
    check_leaf_error(&HeaderError::UnexpectedEnd);
    check_leaf_error(&HeaderError::UnsupportedVersion { version: 14 });
    check_leaf_error(&DecodeError::Malformed);
    check_leaf_error(&DecodeError::UnknownStorageEntryType { index: 9 });
    check_leaf_error(&DecodeError::UnknownStorageHasher { index: 9 });
    check_leaf_error(&DecodeError::UnknownTypeDef { index: 9 });
    check_leaf_error(&OpenError::InsufficientWorkspace);
    check_wrapping_error(&OpenError::from(HeaderError::InvalidMagic));
    check_wrapping_error(&OpenError::from(DecodeError::Malformed));
    check_wrapping_error(&SizeError::from(HeaderError::UnexpectedEnd));
    check_wrapping_error(&SizeError::from(DecodeError::Malformed));
    check_leaf_error(&QueryError::Malformed);
    check_leaf_error(&QueryError::UnknownType);
    check_leaf_error(&FixedSizeError::Malformed);
    check_leaf_error(&FixedSizeError::NestingTooDeep);
    check_leaf_error(&FixedSizeError::UnknownType);
    check_leaf_error(&ItemError::Malformed);
    check_leaf_error(&ItemError::UnknownApiMethod);
    check_leaf_error(&ItemError::UnknownConstant);
    check_leaf_error(&ItemError::UnknownStorageEntry);
    check_leaf_error(&ItemError::UnknownType);
    check_leaf_error(&ItemError::UnknownViewFunction);
    check_leaf_error(&VariantError::Malformed);
    check_leaf_error(&VariantError::NotVariant);
    check_leaf_error(&VariantError::UnknownType);
    check_leaf_error(&VariantError::VariantNotFound);
    check_leaf_error(&ExtensionsError::UnsupportedExtrinsicVersion);
    check_leaf_error(&DefinitionError::Malformed);
    check_leaf_error(&DefinitionError::UnknownTypeDef { index: 8 });
    check_leaf_error(&ViewError::Malformed);
    check_leaf_error(&DepthError::NestingTooDeep);
    check_leaf_error(&PrimitiveError::InvalidPrimitive);
    check_leaf_error(&PrimitiveError::Malformed);
    check_leaf_error(&PrimitiveError::NestingTooDeep);
    check_leaf_error(&PrimitiveError::UnknownType);
    check_leaf_error(&SchemaError::Malformed);
    check_leaf_error(&SchemaError::MetadataMismatch);
    check_leaf_error(&SchemaError::UnknownType);
}

#[test]
fn cursor_encoder_storage_trie_and_proof_error_enums_implement_display_and_error() {
    check_leaf_error(&CursorError::InvalidCursor);
    check_leaf_error(&CursorError::InvalidField);
    check_leaf_error(&CursorError::Malformed);
    check_leaf_error(&CursorError::NestingTooDeep);
    check_leaf_error(&CursorError::UnknownType);
    check_leaf_error(&WalkError::InvalidField);
    check_leaf_error(&WalkError::Malformed);
    check_leaf_error(&WalkError::NestingTooDeep);
    check_leaf_error(&WalkError::UnknownType);
    check_leaf_error(&ChildrenError::Malformed);
    check_leaf_error(&ChildrenError::Unsupported);
    check_leaf_error(&EncodeError::ExpectedFieldBoundary);
    check_leaf_error(&EncodeError::Incomplete);
    check_leaf_error(&EncodeError::InvalidCursor);
    check_leaf_error(&EncodeError::InvalidField);
    check_leaf_error(&EncodeError::InvalidValue);
    check_leaf_error(&EncodeError::LengthOverflow);
    check_leaf_error(&EncodeError::Malformed);
    check_leaf_error(&EncodeError::NestingTooDeep);
    check_leaf_error(&EncodeError::OutputTooSmall { required: 96 });
    check_leaf_error(&EncodeError::UnknownApiMethod);
    check_leaf_error(&EncodeError::UnknownCall);
    check_leaf_error(&EncodeError::UnknownStorageEntry);
    check_leaf_error(&EncodeError::UnknownType);
    check_leaf_error(&EncodeError::UnknownViewFunction);
    check_leaf_error(&KeySizeError::LengthOverflow);
    check_leaf_error(&KeyDecodeError::Malformed);
    check_leaf_error(&KeyDecodeError::MalformedStorageKey);
    check_leaf_error(&KeyDecodeError::OpaqueStorageKey);
    check_leaf_error(&KeyDecodeError::OutputTooSmall { required: Extent { count: 1, bytes: 32 } });
    check_leaf_error(&KeyDecodeError::UnknownStorageEntry);
    check_leaf_error(&KeyDecodeError::UnknownType);
    check_leaf_error(&TrieError::InvalidProofNodeLengths);
    check_leaf_error(&TrieError::Malformed);
    check_leaf_error(&TrieError::Overflow);
    check_leaf_error(&TrieError::ProofNodeMissing);
    check_leaf_error(&IndexError::InsufficientWorkspace);
    check_leaf_error(&IndexError::InvalidProofNodeLengths);
    check_leaf_error(&IndexError::Overflow);
    check_leaf_error(&GenerateError::InvalidCompactPrimitive);
    check_leaf_error(&GenerateError::InvalidField);
    check_leaf_error(&GenerateError::InvalidPrimitive);
    check_leaf_error(&GenerateError::InvalidSpecName);
    check_leaf_error(&GenerateError::InvalidTokenSymbol);
    check_leaf_error(&GenerateError::Malformed);
    check_leaf_error(&GenerateError::MissingLeaf);
    check_leaf_error(&GenerateError::NestingTooDeep);
    check_leaf_error(&GenerateError::OutputTooSmall);
    check_leaf_error(&GenerateError::Overflow);
    check_leaf_error(&GenerateError::ProofGeometryMismatch);
    check_leaf_error(&GenerateError::ScratchTooSmall);
    check_leaf_error(&GenerateError::UnknownType);
    check_leaf_error(&GenerateError::UnsupportedExtrinsicVersion);
    check_leaf_error(&ProofError::DuplicateExtensionIdentifier);
    check_leaf_error(&ProofError::DuplicateLeaf);
    check_leaf_error(&ProofError::IncompleteProof);
    check_leaf_error(&ProofError::InvalidCursor);
    check_leaf_error(&ProofError::InvalidEnvelope);
    check_leaf_error(&ProofError::InvalidField);
    check_leaf_error(&ProofError::Malformed);
    check_leaf_error(&ProofError::MetadataHashMismatch);
    check_leaf_error(&ProofError::MissingLeaf);
    check_leaf_error(&ProofError::NestingTooDeep);
    check_leaf_error(&ProofError::ProofGeometryMismatch);
    check_leaf_error(&ProofError::ProofMalformed);
    check_leaf_error(&ProofError::ScratchTooSmall);
    check_leaf_error(&ProofError::SpecVersionMismatch);
    check_leaf_error(&ProofError::TooLarge);
}

#[test]
fn pure_public_value_types_implement_standard_value_traits() {
    check_value::<TypeId>();
    check_value::<Depth>();
    check_value::<Version>();
    check_value::<Primitive>();
    check_value::<TypeKind>();
    check_value::<TypeForm>();
    check_value::<BitStore>();
    check_value::<BitOrder>();
    check_value::<BitSequenceFormat>();
    check_value::<BitSequenceDef>();
    check_value::<StorageHasher>();
    check_value::<StorageEntryModifier>();
    check_value::<Extent>();
    check_value::<CompactKind>();
    check_value::<Compact>();
    check_value::<IndexedChildren>();
    check_value::<Scope>();
    check_value::<ByteSliceRef>();
    check_value::<ParameterTypeSequenceRef>();
    check_value::<TypeRef>();
    check_value::<ProofSpan>();
    check_value::<ExtensionBounds>();
    check_value::<ExtensionPart>();
    check_value::<PathCursor>();
}
