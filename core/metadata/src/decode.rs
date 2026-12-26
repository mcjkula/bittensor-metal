//! Decoding of Metadata V15 and V16: the header, pallets, extrinsic metadata, runtime APIs, outer
//! enum types and custom values.

use crate::decode::header::{HeaderError, Version};
use crate::registry::portable::DefinitionError;
use crate::registry::wire::ViewError;

mod analysis;
pub mod api;
pub mod census;
mod configuration;
pub mod directory;
pub mod encoding;
pub mod extrinsic;
mod fill;
pub mod header;
mod layout;
pub mod open;
pub mod opened;
pub mod pallet;
pub(crate) mod reachability;
pub(crate) mod resolve;
mod resolver;
pub(crate) mod table;

/// Reasons metadata bytes are rejected after their header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The bytes are not the metadata they claim to be.
    Malformed,
    /// A storage entry type index names no scale-info storage entry type.
    UnknownStorageEntryType {
        /// The index.
        index: u8,
    },
    /// A storage hasher index names no storage hasher.
    UnknownStorageHasher {
        /// The index.
        index: u8,
    },
    /// A type definition kind index names no scale-info definition.
    UnknownTypeDef {
        /// The index.
        index: u8,
    },
}

/// Reasons [`open::Metadata::open`] rejects metadata or its workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    /// The workspace is too short for the tables.
    InsufficientWorkspace,
    /// The header is not a Metadata V15 or V16 header.
    InvalidHeader(HeaderError),
    /// The metadata after the header is rejected.
    MalformedMetadata(DecodeError),
}

/// Reasons a lookup in a decoded metadata fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryError {
    /// The metadata or its workspace holds bytes the lookup cannot read.
    Malformed,
    /// The type id names no type of the registry.
    UnknownType,
}

/// The metadata version and the registry size every item after the registry decodes against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    /// The metadata version.
    pub version: Version,
    /// Number of types in the registry.
    pub type_count: u32,
}

/// Reasons a fixed-size or zero-size lookup fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixedSizeError {
    /// The metadata or its workspace holds bytes the lookup cannot read, or the type's size
    /// overflows.
    Malformed,
    /// The type nests deeper than the budget the caller has left.
    NestingTooDeep,
    /// The type id names no type of the registry.
    UnknownType,
}

/// Reasons a lookup of a named item fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemError {
    /// The metadata or its workspace holds bytes the lookup cannot read.
    Malformed,
    /// The runtime API has no method of that name.
    UnknownApiMethod,
    /// The pallet has no constant of that name.
    UnknownConstant,
    /// The pallet has no storage entry of that name.
    UnknownStorageEntry,
    /// A type id names no type of the registry.
    UnknownType,
    /// The pallet has no view function of that name.
    UnknownViewFunction,
}

/// Reasons a variant lookup fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariantError {
    /// The metadata or its workspace holds bytes the lookup cannot read.
    Malformed,
    /// The type is not an enum.
    NotVariant,
    /// The type id names no type of the registry.
    UnknownType,
    /// The enum has no variant at that index.
    VariantNotFound,
}

/// Reasons the transaction extensions of an extrinsic cannot be listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionsError {
    /// The metadata has no transaction extensions for extrinsic version 4.
    UnsupportedExtrinsicVersion,
}

/// Maps a malformed view to a malformed metadata.
pub(crate) const fn malformed(_: ViewError) -> DecodeError {
    DecodeError::Malformed
}

/// Maps a failed lookup to a failed item lookup.
pub(crate) const fn item(failure: QueryError) -> ItemError {
    match failure {
        QueryError::Malformed => ItemError::Malformed,
        QueryError::UnknownType => ItemError::UnknownType,
    }
}

/// Maps a malformed view to a failed lookup.
pub(crate) const fn unreadable(_: ViewError) -> QueryError {
    QueryError::Malformed
}

/// Maps any rejected metadata item to a failed lookup.
pub(crate) const fn undecodable(_: DecodeError) -> QueryError {
    QueryError::Malformed
}

/// Maps a rejected portable type to its metadata error.
pub(crate) const fn definition(failure: DefinitionError) -> DecodeError {
    match failure {
        DefinitionError::Malformed => DecodeError::Malformed,
        DefinitionError::UnknownTypeDef { index } => DecodeError::UnknownTypeDef { index },
    }
}

#[cfg(test)]
mod tests {
    use core::fmt::Debug;

    use super::*;
    use crate::decode::api::{CustomValueMetadata, RuntimeApi};
    use crate::decode::extrinsic::TransactionExtension;
    use crate::decode::pallet::{Constant, MethodParam, Pallet, ViewFunction};
    use crate::registry::sequence::{Counted, Element};

    const SCOPE: Scope = Scope { version: Version::V16, type_count: 1 };

    /// The encoding of one sequence with a trailing byte, and with an invalid name byte.
    struct Case {
        extended: [u8; 64],
        invalid_name: [u8; 64],
        len: usize,
    }

    impl Case {
        fn new(encoded: &[u8], name_at: usize) -> Self {
            let mut extended = [0_u8; 64];
            // reason: every case is shorter than the buffer.
            for (slot, &byte) in extended.iter_mut().zip(encoded) {
                *slot = byte;
            }
            extended[encoded.len()] = 0xA5;
            let mut invalid_name = extended;
            invalid_name[name_at] = 0xFF;
            Self { extended, invalid_name, len: encoded.len() }
        }
    }

    fn assert_short_sequence_does_not_advance<
        'bytes,
        T: Element<'bytes, Error = DecodeError> + Debug + PartialEq,
    >(
        sequence: &Counted<'bytes, T>,
        context: T::Context,
    ) {
        let short_bytes = sequence.bytes().split_last().unwrap().1;
        let mut short_items = Counted::<T>::from_parts(1, short_bytes, context).iter();
        assert_eq!(short_items.next(), Some(Err(ViewError::Malformed)));
        assert_eq!(short_items.remaining(), 1);
    }

    fn assert_counted<'bytes, T: Element<'bytes, Error = DecodeError> + Debug + PartialEq>(
        case: &'bytes Case,
        context: T::Context,
    ) {
        let encoded = &case.extended[..case.len];
        let extended = &case.extended[..=case.len];
        let (sequence, rest) = Counted::<T>::decode(extended, context).unwrap();
        assert_eq!(sequence.len(), 1);
        assert_eq!(sequence.bytes(), &encoded[1..]);
        assert_eq!(sequence.bytes().as_ptr(), extended[1..].as_ptr());
        assert_eq!(rest, &[0xA5]);
        let mut items = sequence.iter();
        assert!(matches!(items.next(), Some(Ok(_))));
        assert_eq!(items.next(), None);
        assert_short_sequence_does_not_advance(&sequence, context);
        for length in 0..encoded.len() {
            assert_eq!(
                Counted::<T>::decode(&encoded[..length], context),
                Err(DecodeError::Malformed)
            );
        }
        assert_eq!(Counted::<T>::decode(&[1, 0], context), Err(DecodeError::Malformed));
        let invalid_name = &case.invalid_name[..=case.len];
        assert_eq!(Counted::<T>::decode(invalid_name, context), Err(DecodeError::Malformed));
        let (empty, empty_rest) = Counted::<T>::decode(&[0, 0xA5], context).unwrap();
        assert_eq!((empty.len(), empty.bytes()), (0, &[][..]));
        assert_eq!(empty_rest, &[0xA5]);
    }

    #[test]
    fn counted_metadata_sequences_retain_canonical_counts_exact_borrows_and_cursor_bounds() {
        let pallet = Case::new(&[4, 4, b'P', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], 2);
        assert_counted::<Pallet<'_>>(&pallet, SCOPE);
        let constant = Case::new(&[4, 4, b'C', 0, 0, 0, 0], 2);
        assert_counted::<Constant<'_>>(&constant, SCOPE);
        let extension = Case::new(&[4, 4, b'E', 0, 0], 2);
        assert_counted::<TransactionExtension<'_>>(&extension, 1);
        let runtime_api = Case::new(&[4, 4, b'A', 0, 0, 0, 0], 2);
        assert_counted::<RuntimeApi<'_>>(&runtime_api, SCOPE);
        let custom = Case::new(&[4, 4, b'K', 0, 0], 2);
        assert_counted::<CustomValueMetadata<'_>>(&custom, 1);
        let mut view_function = [0_u8; 39];
        view_function[0] = 4;
        view_function[33] = 4;
        view_function[34] = b'V';
        let view_function = Case::new(&view_function, 34);
        assert_counted::<ViewFunction<'_>>(&view_function, 1);
        let param = Case::new(&[4, 4, b'p', 0], 2);
        assert_counted::<MethodParam<'_>>(&param, 1);
    }
}
