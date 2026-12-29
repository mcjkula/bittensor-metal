//! Pallets: storage, calls, events, constants, errors and view functions.

use bittensor_crypto::hash;

use crate::cast;
use crate::decode::header::Version;
use crate::decode::{self, DecodeError, Scope};
use crate::registry::sequence::{Counted, Element};
use crate::registry::{TypeId, wire};

/// Every storage hasher, at its wire index.
const STORAGE_HASHERS: &[StorageHasher] = &[
    StorageHasher::Blake2_128,
    StorageHasher::Blake2_256,
    StorageHasher::Blake2_128Concat,
    StorageHasher::Twox128,
    StorageHasher::Twox256,
    StorageHasher::Twox64Concat,
    StorageHasher::Identity,
];

/// frame-metadata's `ItemDeprecationInfo::NotDeprecated`.
const NOT_DEPRECATED: u8 = 0;

/// frame-metadata's `DeprecationStatus::DeprecatedWithoutNote`, of an item and of a variant.
const DEPRECATED_WITHOUT_NOTE: u8 = 1;

/// frame-metadata's `DeprecationStatus::Deprecated`, of an item and of a variant.
const DEPRECATED: u8 = 2;

/// Bytes of a view function's query id.
pub(crate) const QUERY_ID_BYTES: usize = 32;

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One pallet, with its storage, item types, constants and view functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pallet<'bytes> {
    /// Name of the pallet.
    pub name: &'bytes [u8],
    /// The pallet's storage, if it has one.
    pub storage: Option<Storage<'bytes>>,
    /// Enum type of the pallet's calls.
    pub calls_ty: Option<TypeId>,
    /// Enum type of the pallet's events.
    pub event_ty: Option<TypeId>,
    /// Enum type of the pallet's errors.
    pub error_ty: Option<TypeId>,
    /// The pallet's constants.
    pub constants: Counted<'bytes, Constant<'bytes>>,
    /// The pallet's view functions; V15 has none.
    pub view_functions: Counted<'bytes, ViewFunction<'bytes>>,
    /// Index of the pallet in the runtime.
    pub index: u8,
}

impl<'bytes> Pallet<'bytes> {
    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the constant named `name`, if the pallet has one.
    pub fn constant_by_name(&self, name: &[u8]) -> Result<Option<Constant<'bytes>>, DecodeError> {
        for constant in &self.constants {
            let constant = constant.map_err(decode::malformed)?;
            if constant.name == name {
                return Ok(Some(constant));
            }
        }
        Ok(None)
    }
}

impl<'bytes> Element<'bytes> for Pallet<'bytes> {
    type Context = Scope;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: Scope) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (name, rest) = wire::text(input).map_err(decode::malformed)?;
        let (present, rest) = wire::boolean(rest).map_err(decode::malformed)?;
        let (storage, rest) = if present {
            let (storage, rest) = decode_storage(rest, context)?;
            (Some(storage), rest)
        } else {
            (None, rest)
        };
        decode_after_storage(rest, context, name, storage.as_ref())
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// A pallet's storage: its prefix and its entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Storage<'bytes> {
    /// Prefix of every storage key of the pallet.
    pub prefix: &'bytes [u8],
    /// The storage entries.
    pub entries: Counted<'bytes, StorageEntry<'bytes>>,
}

/// Whether a storage entry without a value reads as absent or as its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StorageEntryModifier {
    /// An absent value reads as absent.
    Optional = 0,
    /// An absent value reads as the default bytes.
    Default = 1,
}

/// One storage entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageEntry<'bytes> {
    /// Name of the entry.
    pub name: &'bytes [u8],
    /// How an absent value reads.
    pub modifier: StorageEntryModifier,
    /// The entry's key and value types.
    pub ty: StorageEntryType<'bytes>,
    /// The encoded default value.
    pub default_bytes: &'bytes [u8],
}

impl<'bytes> Element<'bytes> for StorageEntry<'bytes> {
    type Context = Scope;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: Scope) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (name, rest) = wire::text(input).map_err(decode::malformed)?;
        let (modifier, rest) = wire::byte(rest).map_err(decode::malformed)?;
        let modifier = match modifier {
            0 => StorageEntryModifier::Optional,
            1 => StorageEntryModifier::Default,
            _ => return Err(DecodeError::Malformed),
        };
        let (ty, rest) = decode_entry_type(rest, context.type_count)?;
        let (default_bytes, rest) = wire::bytes(rest).map_err(decode::malformed)?;
        let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
        let rest = skip_item_deprecation(rest, context.version)?;
        Ok((StorageEntry { name, modifier, ty, default_bytes }, rest))
    }
}

/// The key and value types of a storage entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageEntryType<'bytes> {
    /// A map: hashers, key type and value type.
    Map(StorageMap<'bytes>),
    /// A single value of a type.
    Plain(TypeId),
}

impl StorageEntryType<'_> {
    /// Returns the type of the stored value.
    #[must_use]
    pub const fn value_ty(&self) -> TypeId {
        match self {
            Self::Map(map) => map.value_ty,
            Self::Plain(ty) => *ty,
        }
    }
}

/// The hashers, key type and value type of a storage map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageMap<'bytes> {
    /// One hasher index per key part; each is a valid [`StorageHasher`].
    pub hashers: &'bytes [u8],
    /// Type of the key.
    pub key_ty: TypeId,
    /// Type of the value.
    pub value_ty: TypeId,
}

/// A hasher of a storage key part, by its wire index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StorageHasher {
    /// `BLAKE2b` with a 16-byte digest.
    Blake2_128 = 0,
    /// `BLAKE2b` with a 32-byte digest.
    Blake2_256 = 1,
    /// `BLAKE2b` with a 16-byte digest, followed by the key.
    Blake2_128Concat = 2,
    /// xxHash64 in two lanes.
    Twox128 = 3,
    /// xxHash64 in four lanes.
    Twox256 = 4,
    /// xxHash64 in one lane, followed by the key.
    Twox64Concat = 5,
    /// The key itself.
    Identity = 6,
}

impl StorageHasher {
    /// Returns the hasher with wire index `index`.
    #[must_use]
    pub fn try_from_index(index: u8) -> Option<Self> {
        STORAGE_HASHERS.get(usize::from(index)).copied()
    }

    /// Returns whether the hashed key ends with the key itself, so that the key can be read
    /// back.
    #[must_use]
    pub const fn carries_key(self) -> bool {
        match self {
            Self::Blake2_128Concat | Self::Twox64Concat | Self::Identity => true,
            Self::Blake2_128 | Self::Blake2_256 | Self::Twox128 | Self::Twox256 => false,
        }
    }

    /// Returns the bytes of the digest the hasher writes before any key.
    #[must_use]
    pub const fn digest_len(self) -> usize {
        match self {
            Self::Blake2_128 | Self::Blake2_128Concat => hash::BLAKE2_128_BYTES,
            Self::Twox128 => hash::TWOX_128_BYTES,
            Self::Blake2_256 => hash::BLAKE2_256_BYTES,
            Self::Twox256 => hash::TWOX_256_BYTES,
            Self::Twox64Concat => hash::TWOX_64_BYTES,
            Self::Identity => 0,
        }
    }
}

/// One constant of a pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constant<'bytes> {
    /// Name of the constant.
    pub name: &'bytes [u8],
    /// Type of the constant.
    pub ty: TypeId,
    /// The encoded value.
    pub value: &'bytes [u8],
}

impl<'bytes> Element<'bytes> for Constant<'bytes> {
    type Context = Scope;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: Scope) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (name, rest) = wire::text(input).map_err(decode::malformed)?;
        let (ty, rest) = wire::type_id(rest, context.type_count).map_err(decode::malformed)?;
        let (value, rest) = wire::bytes(rest).map_err(decode::malformed)?;
        let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
        let rest = skip_item_deprecation(rest, context.version)?;
        Ok((Constant { name, ty, value }, rest))
    }
}

/// A named parameter of a runtime API method or a view function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodParam<'bytes> {
    /// Name of the parameter.
    pub name: &'bytes [u8],
    /// Type of the parameter.
    pub ty: TypeId,
}

impl<'bytes> Element<'bytes> for MethodParam<'bytes> {
    type Context = u32;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: u32) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (name, rest) = wire::text(input).map_err(decode::malformed)?;
        let (ty, rest) = wire::type_id(rest, context).map_err(decode::malformed)?;
        Ok((MethodParam { name, ty }, rest))
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One view function of a pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewFunction<'bytes> {
    /// The 32-byte id that queries the function.
    pub query_id: &'bytes [u8],
    /// Name of the function.
    pub name: &'bytes [u8],
    /// The parameters.
    pub params: Counted<'bytes, MethodParam<'bytes>>,
    /// Type of the result.
    pub output_ty: TypeId,
}

impl<'bytes> ViewFunction<'bytes> {
    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns the view function named `name` among `functions`, if there is one.
    pub fn by_name(
        functions: &Counted<'bytes, Self>,
        name: &[u8],
    ) -> Result<Option<Self>, DecodeError> {
        for function in functions {
            let function = function.map_err(decode::malformed)?;
            if function.name == name {
                return Ok(Some(function));
            }
        }
        Ok(None)
    }
}

impl<'bytes> Element<'bytes> for ViewFunction<'bytes> {
    type Context = u32;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    fn decode(input: &'bytes [u8], context: u32) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (query_id, rest) = wire::take(input, QUERY_ID_BYTES).map_err(decode::malformed)?;
        let (name, rest) = wire::text(rest).map_err(decode::malformed)?;
        let (params, rest) = Counted::decode(rest, context)?;
        let (output_ty, rest) = wire::type_id(rest, context).map_err(decode::malformed)?;
        let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
        let rest = skip_item_deprecation(rest, Version::V16)?;
        Ok((ViewFunction { query_id, name, params, output_ty }, rest))
    }
}

/// Decodes the part of a pallet that follows its storage.
pub(crate) fn decode_after_storage<'bytes>(
    input: &'bytes [u8],
    scope: Scope,
    name: &'bytes [u8],
    storage: Option<&Storage<'bytes>>,
) -> Result<(Pallet<'bytes>, &'bytes [u8]), DecodeError> {
    let storage = storage.copied();
    let (calls_ty, rest) = decode_optional_enum_type(input, scope)?;
    let (event_ty, rest) = decode_optional_enum_type(rest, scope)?;
    let (constants, rest) = Counted::decode(rest, scope)?;
    let (error_ty, rest) = decode_optional_enum_type(rest, scope)?;
    let (view_functions, rest) = match scope.version {
        Version::V15 => (Counted::from_parts(0, &[], scope.type_count), rest),
        Version::V16 => {
            let rest = skip_associated_types(rest, scope.type_count)?;
            Counted::decode(rest, scope.type_count)?
        }
    };
    let (index, rest) = wire::byte(rest).map_err(decode::malformed)?;
    let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
    let rest = skip_item_deprecation(rest, scope.version)?;
    let pallet =
        Pallet { name, storage, calls_ty, event_ty, error_ty, constants, view_functions, index };
    Ok((pallet, rest))
}

/// Which optional pallet enum type to read after storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PalletEnum {
    /// The pallet's event enum.
    Event,
    /// The pallet's error enum.
    Error,
}

/// Finds the constant named `name` starting just after a pallet's storage, skipping calls and
/// events without decoding errors, associated types, view functions, or pallet docs.
pub(crate) fn constant_after_storage<'input>(
    input: &'input [u8],
    scope: Scope,
    name: &[u8],
) -> Result<Option<Constant<'input>>, DecodeError> {
    let (_, rest) = decode_optional_enum_type(input, scope)?;
    let (_, rest) = decode_optional_enum_type(rest, scope)?;
    let (count, mut rest) = wire::length(rest).map_err(decode::malformed)?;
    for _ in 0..count {
        let (constant, after) = decode_constant_unchecked(rest, scope)?;
        if constant.name == name {
            return Ok(Some(constant));
        }
        rest = after;
    }
    Ok(None)
}

/// Decodes a storage entry during pass 2 (UTF-8 already verified in pass 1) and returns its name.
pub(crate) fn decode_storage_entry_name_unchecked(
    input: &[u8],
    scope: Scope,
) -> Result<(&[u8], &[u8]), DecodeError> {
    let (name, rest) = wire::bytes(input).map_err(decode::malformed)?;
    let (modifier, rest) = wire::byte(rest).map_err(decode::malformed)?;
    if modifier > 1 {
        return Err(DecodeError::Malformed);
    }
    let (_, rest) = decode_entry_type(rest, scope.type_count)?;
    let (_, rest) = wire::bytes(rest).map_err(decode::malformed)?;
    let rest = wire::skip_strings_unchecked(rest).map_err(decode::malformed)?;
    let rest = skip_item_deprecation_unchecked(rest, scope.version)?;
    Ok((name, rest))
}

/// Decodes a constant without re-validating UTF-8 already checked when metadata opened.
pub(crate) fn decode_constant_unchecked(
    input: &[u8],
    scope: Scope,
) -> Result<(Constant<'_>, &[u8]), DecodeError> {
    let (name, rest) = wire::bytes(input).map_err(decode::malformed)?;
    let (ty, rest) = wire::type_id(rest, scope.type_count).map_err(decode::malformed)?;
    let (value, rest) = wire::bytes(rest).map_err(decode::malformed)?;
    let rest = wire::skip_strings_unchecked(rest).map_err(decode::malformed)?;
    let rest = skip_item_deprecation_unchecked(rest, scope.version)?;
    Ok((Constant { name, ty, value }, rest))
}

/// Decodes an optional enum type during pass 2 without re-validating deprecation note UTF-8.
pub(crate) fn decode_optional_enum_type_unchecked(
    input: &[u8],
    scope: Scope,
) -> Result<(Option<TypeId>, &[u8]), DecodeError> {
    let (present, rest) = wire::boolean(input).map_err(decode::malformed)?;
    if !present {
        return Ok((None, rest));
    }
    let (ty, rest) = wire::type_id(rest, scope.type_count).map_err(decode::malformed)?;
    let rest = skip_enum_deprecation_unchecked(rest, scope.version)?;
    Ok((Some(ty), rest))
}

/// Skips associated types during pass 2 without re-validating UTF-8 already checked in pass 1.
pub(crate) fn skip_associated_types_unchecked(
    input: &[u8],
    type_count: u32,
) -> Result<&[u8], DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    for _ in 0..count {
        (_, rest) = wire::bytes(rest).map_err(decode::malformed)?;
        (_, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
        rest = wire::skip_strings_unchecked(rest).map_err(decode::malformed)?;
    }
    Ok(rest)
}

/// Skips a V16 item deprecation record without re-validating UTF-8 already checked in pass 1.
pub(crate) fn skip_item_deprecation_unchecked(
    input: &[u8],
    version: Version,
) -> Result<&[u8], DecodeError> {
    if version == Version::V15 {
        return Ok(input);
    }
    let (status, rest) = wire::byte(input).map_err(decode::malformed)?;
    match status {
        NOT_DEPRECATED | DEPRECATED_WITHOUT_NOTE => Ok(rest),
        DEPRECATED => skip_deprecation_note_unchecked(rest),
        _ => Err(DecodeError::Malformed),
    }
}

/// Skips V16 enum deprecation records without re-validating UTF-8 already checked in pass 1.
fn skip_enum_deprecation_unchecked(input: &[u8], version: Version) -> Result<&[u8], DecodeError> {
    if version == Version::V15 {
        return Ok(input);
    }
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    let mut previous: Option<u8> = None;
    for _ in 0..count {
        let (variant_index, after_index) = wire::byte(rest).map_err(decode::malformed)?;
        if previous.is_some_and(|prior| variant_index <= prior) {
            return Err(DecodeError::Malformed);
        }
        previous = Some(variant_index);
        let (status, after) = wire::byte(after_index).map_err(decode::malformed)?;
        rest = match status {
            DEPRECATED_WITHOUT_NOTE => after,
            DEPRECATED => skip_deprecation_note_unchecked(after)?,
            _ => return Err(DecodeError::Malformed),
        };
    }
    Ok(rest)
}

/// Skips a deprecation note and its optional replacement without re-validating UTF-8.
fn skip_deprecation_note_unchecked(input: &[u8]) -> Result<&[u8], DecodeError> {
    let (_, rest) = wire::bytes(input).map_err(decode::malformed)?;
    let (present, rest) = wire::boolean(rest).map_err(decode::malformed)?;
    if !present {
        return Ok(rest);
    }
    let (_, rest) = wire::bytes(rest).map_err(decode::malformed)?;
    Ok(rest)
}

/// Decodes only the event or error enum type of a pallet starting just after its storage,
/// skipping calls (and constants for error) without staging a full [`Pallet`] on the stack.
pub(crate) fn enum_type_after_storage(
    input: &[u8],
    scope: Scope,
    which: PalletEnum,
) -> Result<Option<TypeId>, DecodeError> {
    let (_, rest) = decode_optional_enum_type(input, scope)?;
    let (event_ty, rest) = decode_optional_enum_type(rest, scope)?;
    if which == PalletEnum::Event {
        return Ok(event_ty);
    }
    let (_, rest) = Counted::<Constant<'_>>::decode(rest, scope)?;
    let (error_ty, _) = decode_optional_enum_type(rest, scope)?;
    Ok(error_ty)
}

/// Decodes only the view functions of a pallet starting just after its storage, skipping calls,
/// events, constants, errors and associated types without staging a full [`Pallet`] on the stack.
pub(crate) fn view_functions_after_storage(
    input: &[u8],
    scope: Scope,
) -> Result<Counted<'_, ViewFunction<'_>>, DecodeError> {
    if scope.version == Version::V15 {
        return Ok(Counted::from_parts(0, &[], scope.type_count));
    }
    let (_, rest) = decode_optional_enum_type(input, scope)?;
    let (_, rest) = decode_optional_enum_type(rest, scope)?;
    let (_, rest) = Counted::<Constant<'_>>::decode(rest, scope)?;
    let (_, rest) = decode_optional_enum_type(rest, scope)?;
    let rest = skip_associated_types(rest, scope.type_count)?;
    let (view_functions, _) = Counted::decode(rest, scope.type_count)?;
    Ok(view_functions)
}

/// Decodes an optional enum type of a pallet with its V16 deprecation records.
pub(crate) fn decode_optional_enum_type(
    input: &[u8],
    scope: Scope,
) -> Result<(Option<TypeId>, &[u8]), DecodeError> {
    let (present, rest) = wire::boolean(input).map_err(decode::malformed)?;
    if !present {
        return Ok((None, rest));
    }
    let (ty, rest) = wire::type_id(rest, scope.type_count).map_err(decode::malformed)?;
    let rest = skip_enum_deprecation(rest, scope.version)?;
    Ok((Some(ty), rest))
}

/// Decodes a pallet's storage.
fn decode_storage(input: &[u8], scope: Scope) -> Result<(Storage<'_>, &[u8]), DecodeError> {
    let (prefix, rest) = wire::text(input).map_err(decode::malformed)?;
    let (entries, rest) = Counted::decode(rest, scope)?;
    Ok((Storage { prefix, entries }, rest))
}

/// Decodes the type of a storage entry.
fn decode_entry_type(
    input: &[u8],
    type_count: u32,
) -> Result<(StorageEntryType<'_>, &[u8]), DecodeError> {
    let (index, rest) = wire::byte(input).map_err(decode::malformed)?;
    match index {
        0 => {
            let (ty, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
            Ok((StorageEntryType::Plain(ty), rest))
        }
        1 => {
            let (map, rest) = decode_map(rest, type_count)?;
            Ok((StorageEntryType::Map(map), rest))
        }
        _ => Err(DecodeError::UnknownStorageEntryType { index }),
    }
}

/// Decodes the hashers and types of a storage map.
fn decode_map(input: &[u8], type_count: u32) -> Result<(StorageMap<'_>, &[u8]), DecodeError> {
    let (count, rest) = wire::length(input).map_err(decode::malformed)?;
    if count == 0 {
        return Err(DecodeError::Malformed);
    }
    let (hashers, rest) =
        wire::take(rest, cast::widen_u32_to_usize(count)).map_err(decode::malformed)?;
    if let Some(&index) =
        hashers.iter().find(|&&index| StorageHasher::try_from_index(index).is_none())
    {
        return Err(DecodeError::UnknownStorageHasher { index });
    }
    let (key_ty, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    let (value_ty, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    Ok((StorageMap { hashers, key_ty, value_ty }, rest))
}

/// Skips the associated types of a V16 pallet: each a name, a type and documentation.
pub(crate) fn skip_associated_types(input: &[u8], type_count: u32) -> Result<&[u8], DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    for _ in 0..count {
        (_, rest) = wire::text(rest).map_err(decode::malformed)?;
        (_, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
        rest = wire::skip_strings(rest).map_err(decode::malformed)?;
    }
    Ok(rest)
}

/// Skips the deprecation record of a V16 item.
pub(crate) fn skip_item_deprecation(input: &[u8], version: Version) -> Result<&[u8], DecodeError> {
    if version == Version::V15 {
        return Ok(input);
    }
    let (status, rest) = wire::byte(input).map_err(decode::malformed)?;
    match status {
        NOT_DEPRECATED | DEPRECATED_WITHOUT_NOTE => Ok(rest),
        DEPRECATED => skip_deprecation_note(rest),
        _ => Err(DecodeError::Malformed),
    }
}

/// Skips the deprecation records of the variants of a V16 enum.
fn skip_enum_deprecation(input: &[u8], version: Version) -> Result<&[u8], DecodeError> {
    if version == Version::V15 {
        return Ok(input);
    }
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    let mut previous: Option<u8> = None;
    for _ in 0..count {
        let (variant_index, after_index) = wire::byte(rest).map_err(decode::malformed)?;
        if previous.is_some_and(|prior| variant_index <= prior) {
            return Err(DecodeError::Malformed);
        }
        previous = Some(variant_index);
        let (status, after) = wire::byte(after_index).map_err(decode::malformed)?;
        rest = match status {
            DEPRECATED_WITHOUT_NOTE => after,
            DEPRECATED => skip_deprecation_note(after)?,
            _ => return Err(DecodeError::Malformed),
        };
    }
    Ok(rest)
}

/// Skips a deprecation note and its optional replacement.
fn skip_deprecation_note(input: &[u8]) -> Result<&[u8], DecodeError> {
    let (_, rest) = wire::text(input).map_err(decode::malformed)?;
    let (present, rest) = wire::boolean(rest).map_err(decode::malformed)?;
    if !present {
        return Ok(rest);
    }
    let (_, rest) = wire::text(rest).map_err(decode::malformed)?;
    Ok(rest)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;
    use crate::decode::open::Metadata;
    use crate::decode::{OpenError, census};
    use crate::registry::portable;

    const V15_PALLET: [u8; 30] = [
        4, 80, 1, 4, 80, 4, 4, 83, 1, 0, 0, 4, 42, 0, 1, 0, 1, 0, 4, 4, 75, 0, 4, 42, 0, 1, 0, 7,
        0, 0,
    ];
    const V16_PALLET: [u8; 38] = [
        4, 80, 1, 4, 80, 4, 4, 83, 1, 0, 0, 4, 42, 0, 1, 1, 0, 0, 1, 0, 0, 4, 4, 75, 0, 4, 42, 0,
        1, 1, 0, 0, 0, 0, 7, 0, 1, 0,
    ];

    fn assert_storage(pallet: &Pallet<'_>, encoded: &[u8]) {
        let mut entries = pallet.storage.unwrap().entries.iter();
        let copied = entries.clone();
        let entry = entries.next().unwrap().unwrap();
        assert_eq!(entry.name, b"S");
        assert_eq!(entry.modifier, StorageEntryModifier::Default);
        assert_eq!(entry.ty, StorageEntryType::Plain(TypeId::new(0)));
        assert_eq!(entry.default_bytes, &[42]);
        assert_eq!(entry.default_bytes.as_ptr(), encoded[12..].as_ptr());
        assert_eq!(copied.clone().next(), Some(Ok(entry)));
        assert_eq!(entries.next(), None);
    }

    fn assert_pallet(encoded: &[u8], version: Version) {
        let scope = Scope { version, type_count: 1 };
        let (pallet, rest) = Pallet::decode(encoded, scope).unwrap();
        assert_eq!(rest, &[0]);
        assert_eq!(pallet.name, b"P");
        assert_eq!(pallet.index, 7);
        assert_eq!(pallet.calls_ty, Some(TypeId::new(0)));
        assert_eq!(pallet.event_ty, pallet.calls_ty);
        assert_eq!(pallet.error_ty, pallet.calls_ty);
        assert_eq!(pallet.view_functions.len(), 0);
        assert_storage(&pallet, encoded);
        assert_eq!(pallet.constant_by_name(b"K").unwrap().unwrap().value, &[42]);
        assert_eq!(pallet.constant_by_name(b"Q"), Ok(None));
        let body = encoded.split_last().unwrap().1;
        for length in 0..body.len() {
            assert_eq!(Pallet::decode(&body[..length], scope), Err(DecodeError::Malformed));
        }
    }

    #[test]
    fn v15_and_v16_pallets_retain_storage_and_constant_boundaries() {
        assert_pallet(&V15_PALLET, Version::V15);
        assert_pallet(&V16_PALLET, Version::V16);
    }

    #[test]
    fn view_function_records_reject_every_truncated_body() {
        let mut encoded = [7_u8; 39];
        encoded[0] = 4;
        // reason: the six bytes after the query id fill the rest of `encoded`.
        for (slot, byte) in encoded[33..].iter_mut().zip([4, b'V', 0, 0, 0, 1]) {
            *slot = byte;
        }
        let (functions, rest) = Counted::<ViewFunction<'_>>::decode(&encoded, 1).unwrap();
        assert_eq!(rest, &[]);
        assert_eq!(functions.len(), 1);
        let function = ViewFunction::by_name(&functions, b"V").unwrap().unwrap();
        assert_eq!(function.query_id, &[7; 32]);
        assert_eq!(function.output_ty, TypeId::new(0));
        assert_eq!(ViewFunction::by_name(&functions, b"W"), Ok(None));
        for length in 0..encoded.len() {
            assert_eq!(
                Counted::<ViewFunction<'_>>::decode(&encoded[..length], 1),
                Err(DecodeError::Malformed)
            );
        }
    }

    #[test]
    fn storage_entry_type_and_hasher_indexes_past_the_last_are_unknown() {
        let scope = Scope { version: Version::V15, type_count: 1 };
        let plain = [4_u8, b'S', 0, 0, 0, 0, 0];
        assert_eq!(StorageEntry::decode(&plain, scope).unwrap().1, &[]);
        let mut entry_type = plain;
        entry_type[3] = 2;
        assert_eq!(
            StorageEntry::decode(&entry_type, scope),
            Err(DecodeError::UnknownStorageEntryType { index: 2 })
        );
        for index in 0..=u8::MAX {
            let map = [4_u8, b'S', 0, 1, 4, index, 0, 0, 0, 0];
            let expected =
                if index <= 6 { Ok(()) } else { Err(DecodeError::UnknownStorageHasher { index }) };
            assert_eq!(StorageEntry::decode(&map, scope).map(|_| ()), expected);
            assert_eq!(StorageHasher::try_from_index(index).is_some(), index <= 6);
        }
        let mut modifier = plain;
        modifier[2] = 2;
        assert_eq!(StorageEntry::decode(&modifier, scope), Err(DecodeError::Malformed));
    }

    #[test]
    fn deprecation_records_accept_only_their_statuses() {
        assert_eq!(skip_item_deprecation(&[3], Version::V15), Ok(&[3_u8][..]));
        for status in [0_u8, 1] {
            assert_eq!(skip_item_deprecation(&[status], Version::V16), Ok(&[][..]));
        }
        assert_eq!(skip_item_deprecation(&[2, 4, b'n', 0], Version::V16), Ok(&[][..]));
        assert_eq!(skip_item_deprecation(&[2, 4, b'n', 1, 4, b's'], Version::V16), Ok(&[][..]));
        assert_eq!(skip_item_deprecation(&[3], Version::V16), Err(DecodeError::Malformed));
        assert_eq!(skip_enum_deprecation(&[4, 0, 1], Version::V16), Ok(&[][..]));
        assert_eq!(skip_enum_deprecation(&[4, 0, 0], Version::V16), Err(DecodeError::Malformed));
        assert_eq!(skip_enum_deprecation(&[4, 0, 3], Version::V16), Err(DecodeError::Malformed));
    }

    /// Returns the pallets of the pinned metadata.
    fn pinned_pallets() -> Counted<'static, Pallet<'static>> {
        let (type_count, mut rest) =
            compact::decode::<u32>(&subtensor_metadata::METADATA[5..]).unwrap();
        for _ in 0..type_count {
            rest = portable::decode_portable_type(rest, type_count).unwrap().1;
        }
        let scope = Scope { version: Version::V16, type_count };
        Counted::<Pallet<'_>>::decode(rest, scope).unwrap().0
    }

    /// Returns whether opening `bytes` fails as malformed.
    fn malformed_open(bytes: &[u8]) -> bool {
        let mut work =
            alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
        Metadata::init(bytes, &mut work).err()
            == Some(OpenError::MalformedMetadata(DecodeError::Malformed))
    }

    /// Returns the pinned metadata with the pallet name at `at` replaced by `name`.
    fn renamed(at: usize, name: &[u8]) -> Vec<u8> {
        let mut altered = Vec::from(subtensor_metadata::METADATA);
        // reason: the replacement has the length of the name it replaces.
        for (slot, &byte) in altered[at..].iter_mut().zip(name) {
            *slot = byte;
        }
        altered
    }

    #[test]
    fn initialization_rejects_a_reused_pallet_name_and_index() {
        let pallets = pinned_pallets();
        let mut target = None;
        for read in &pallets {
            let pallet = read.unwrap();
            if pallet.calls_ty.is_none() {
                target = Some(pallet);
            }
        }
        let target = target.unwrap();
        let view_functions = target.view_functions.bytes();
        let index_at = wire::offset_in(subtensor_metadata::METADATA, view_functions).unwrap();
        let index_at = index_at.checked_add(view_functions.len()).unwrap();
        assert_eq!(subtensor_metadata::METADATA[index_at], target.index);
        let name_at = wire::offset_in(subtensor_metadata::METADATA, target.name).unwrap();
        let mut reindexed = false;
        let mut renamed_once = false;
        for read in &pallets {
            let pallet = read.unwrap();
            if pallet.name == target.name {
                continue;
            }
            if !reindexed && pallet.calls_ty.is_none() {
                let mut altered = Vec::from(subtensor_metadata::METADATA);
                altered[index_at] = pallet.index;
                assert!(malformed_open(&altered), "index {}", pallet.index);
                reindexed = true;
            }
            if !renamed_once && pallet.name.len() == target.name.len() {
                assert!(malformed_open(&renamed(name_at, pallet.name)));
                renamed_once = true;
            }
        }
        assert!(reindexed && renamed_once);
    }

    #[test]
    fn storage_map_rejects_zero_hashers() {
        // 0 hashers, key_ty = 0, value_ty = 0.
        assert_eq!(decode_map(&[0, 0, 0], 1), Err(DecodeError::Malformed));
        // 1 valid hasher (Blake2_128 = 0), key_ty = 0, value_ty = 0 passes.
        let (_, rest) = decode_map(&[4, 0, 0, 0], 1).unwrap();
        assert_eq!(rest, &[]);
    }

    #[test]
    fn enum_deprecation_info_enforces_strictly_ascending_variant_keys() {
        // Strictly ascending keys 0, 2, 5 with DeprecatedWithoutNote (1).
        let ascending = [12_u8, 0, 1, 2, 1, 5, 1];
        assert_eq!(skip_enum_deprecation(&ascending, Version::V16), Ok(&[][..]));

        // Duplicate key (1, 1) must be rejected.
        let duplicate = [8_u8, 1, 1, 1, 1];
        assert_eq!(skip_enum_deprecation(&duplicate, Version::V16), Err(DecodeError::Malformed));

        // Out-of-order keys (3, 1) must be rejected.
        let reversed = [8_u8, 3, 1, 1, 1];
        assert_eq!(skip_enum_deprecation(&reversed, Version::V16), Err(DecodeError::Malformed));
    }
}
