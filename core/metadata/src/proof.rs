//! RFC-0078 metadata proofs: the metadata digest, proof generation, and verification of a proof
//! with the transaction or value it covers.

use core::error::Error;
use core::fmt;

use crate::decode::{ExtensionsError, QueryError};
use crate::depth::DepthError;
use crate::query::PrimitiveError;
use crate::registry::wire::ViewError;
use crate::value::WalkError;

pub mod generate;
mod graph;
pub mod leaf;
pub mod merkle;
pub mod parts;
pub mod record;
mod root;
mod siblings;
mod synthetic;
pub mod transaction;
pub mod value;
pub mod verified;
pub mod verify;
pub mod wire;

/// Why a metadata digest or a proof cannot be generated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerateError {
    /// A compact wraps a primitive that is not an unsigned integer.
    InvalidCompactPrimitive,
    /// A value does not encode the type it should, or the root type has no path.
    InvalidField,
    /// A compact wraps no single primitive.
    InvalidPrimitive,
    /// The spec name is not UTF-8.
    InvalidSpecName,
    /// The token symbol is not UTF-8.
    InvalidTokenSymbol,
    /// The metadata, call or extension bytes are malformed.
    Malformed,
    /// The metadata has no type an extrinsic reaches, or the value's type is not among them.
    MissingLeaf,
    /// A type nests deeper than the limit.
    NestingTooDeep,
    /// The output is smaller than the proof.
    OutputTooSmall,
    /// A size overflows.
    Overflow,
    /// The proof's tree walk does not match its measurement.
    ProofGeometryMismatch,
    /// The scratch is smaller than the measurement.
    ScratchTooSmall,
    /// A type id names no type of the metadata.
    UnknownType,
    /// The metadata has no transaction extensions for extrinsic version 4.
    UnsupportedExtrinsicVersion,
}

impl GenerateError {
    /// Returns the failure of a metadata query.
    pub(crate) const fn query(failure: QueryError) -> Self {
        match failure {
            QueryError::Malformed => Self::Malformed,
            QueryError::UnknownType => Self::UnknownType,
        }
    }

    /// Returns the failure of a metadata read.
    pub(crate) const fn view(failure: ViewError) -> Self {
        let ViewError::Malformed = failure;
        Self::Malformed
    }

    /// Returns the failure of a value walk.
    pub(crate) const fn walk(failure: WalkError) -> Self {
        match failure {
            WalkError::Malformed => Self::Malformed,
            WalkError::UnknownType => Self::UnknownType,
            WalkError::InvalidField => Self::InvalidField,
            WalkError::NestingTooDeep => Self::NestingTooDeep,
        }
    }

    /// Returns the failure of a primitive resolution.
    pub(crate) const fn primitive(failure: PrimitiveError) -> Self {
        match failure {
            PrimitiveError::Malformed => Self::Malformed,
            PrimitiveError::UnknownType => Self::UnknownType,
            PrimitiveError::InvalidPrimitive => Self::InvalidPrimitive,
            PrimitiveError::NestingTooDeep => Self::NestingTooDeep,
        }
    }

    /// Returns the failure of a nesting check.
    pub(crate) const fn depth(failure: DepthError) -> Self {
        let DepthError::NestingTooDeep = failure;
        Self::NestingTooDeep
    }

    /// Returns the failure of reading the transaction extensions.
    pub(crate) const fn extensions(failure: ExtensionsError) -> Self {
        let ExtensionsError::UnsupportedExtrinsicVersion = failure;
        Self::UnsupportedExtrinsicVersion
    }
}

impl fmt::Display for GenerateError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::UnsupportedExtrinsicVersion => "metadata has no extrinsic version 4 extensions",
            Self::UnknownType => "type id names no registered type",
            Self::InvalidPrimitive => "compact wraps no single primitive",
            Self::InvalidCompactPrimitive => "compact wraps no unsigned integer",
            Self::InvalidField => "value does not encode its type",
            Self::NestingTooDeep => "type nesting exceeds the limit",
            Self::Overflow => "size overflows",
            Self::Malformed => "metadata or value is malformed",
            Self::MissingLeaf => "proof has no leaf",
            Self::ProofGeometryMismatch => "proof tree does not match its measurement",
            Self::InvalidSpecName => "spec name is not UTF-8",
            Self::InvalidTokenSymbol => "token symbol is not UTF-8",
            Self::ScratchTooSmall => "scratch is too small",
            Self::OutputTooSmall => "output is too small",
        })
    }
}

impl Error for GenerateError {}

/// Why a proof, or the transaction or value it covers, does not verify.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofError {
    /// The proof's extrinsic metadata repeats an extension identifier.
    DuplicateExtensionIdentifier,
    /// The proof repeats a leaf.
    DuplicateLeaf,
    /// A type the proof or a value needs is not in the proof.
    IncompleteProof,
    /// A value cursor's state is not one a cursor reaches.
    InvalidCursor,
    /// The value envelope is not a version byte, a root type and a proof.
    InvalidEnvelope,
    /// A compact wraps no compact-encodable integer.
    InvalidField,
    /// A value is not an encoding of its type, or bytes follow it.
    Malformed,
    /// The extension list has no enabled `CheckMetadataHash` committing to the proof's digest.
    MetadataHashMismatch,
    /// The proof has no leaf.
    MissingLeaf,
    /// A value nests deeper than the limit.
    NestingTooDeep,
    /// The leaf indexes and sibling hashes do not form the tree.
    ProofGeometryMismatch,
    /// The proof is not an RFC-0078 proof.
    ProofMalformed,
    /// The scratch is smaller than the proof needs.
    ScratchTooSmall,
    /// `CheckSpecVersion` names another runtime version than the proof.
    SpecVersionMismatch,
    /// The extension bounds overflow.
    TooLarge,
}

impl ProofError {
    /// Returns the failure of a value walk over the proof.
    pub(crate) const fn walk(failure: WalkError) -> Self {
        match failure {
            WalkError::Malformed => Self::Malformed,
            WalkError::UnknownType => Self::IncompleteProof,
            WalkError::InvalidField => Self::InvalidField,
            WalkError::NestingTooDeep => Self::NestingTooDeep,
        }
    }
}

impl fmt::Display for ProofError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::DuplicateExtensionIdentifier => {
                "proof repeats a transaction extension identifier"
            }
            Self::DuplicateLeaf => "proof repeats a type tree leaf",
            Self::IncompleteProof => "proof omits a referenced type",
            Self::InvalidCursor => "proof value cursor state is invalid",
            Self::InvalidEnvelope => "proof value envelope is invalid",
            Self::InvalidField => "compact wraps no compact-encodable integer",
            Self::Malformed => "value does not encode its type",
            Self::MetadataHashMismatch => "transaction metadata hash does not match the proof",
            Self::MissingLeaf => "proof has no leaf",
            Self::NestingTooDeep => "value nesting exceeds the limit",
            Self::ProofGeometryMismatch => "proof tree does not match its leaf indexes",
            Self::ProofMalformed => "proof encoding is malformed",
            Self::ScratchTooSmall => "scratch is too small",
            Self::SpecVersionMismatch => "transaction spec version does not match the proof",
            Self::TooLarge => "extension bounds overflow",
        })
    }
}

impl Error for ProofError {}

/// Maps a lookup in a verified proof to the proof's failure.
pub(crate) const fn incomplete(failure: QueryError) -> ProofError {
    match failure {
        QueryError::Malformed => ProofError::ProofMalformed,
        QueryError::UnknownType => ProofError::IncompleteProof,
    }
}

/// Maps a malformed proof read to the proof's failure.
pub(crate) const fn malformed(_: ViewError) -> ProofError {
    ProofError::ProofMalformed
}
