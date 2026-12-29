//! Status mappings for signing transaction failures.

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::ProofError;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::trie::{IndexError, TrieError};
use bittensor_runtime::encoding::{EncodingError, GenesisError, VariantError};
use bittensor_runtime::signed::in_place::InPlaceError;
use bittensor_subtensor::call_preimage::{DistinctError, PreimageError, RelationError};
use bittensor_subtensor::signing_transaction::{
    HeaderError, MortalityError, PrepareError, SigningError,
};
use bittensor_subtensor::storage_value::LookupError;

use crate::status::Status;

/// The status of a transaction that does not prepare.
pub(crate) const fn prepare(failure: PrepareError) -> Status {
    match failure {
        PrepareError::UnsupportedExtrinsicVersion => Status::RuntimeUnsupportedExtrinsicVersion,
        PrepareError::InvalidType(query) => match query {
            QueryError::UnknownType => Status::RuntimeMetadataMismatch,
            QueryError::Malformed => Status::MetadataMalformed,
        },
        PrepareError::InvalidEncoding(inner) => encoding(inner),
        PrepareError::InvalidRelations(inner) => relation(inner),
    }
}

/// The status of an address or signature type that gives no tags: an unknown type reports as an
/// incomplete proof.
pub(crate) const fn encoding(failure: EncodingError) -> Status {
    match failure {
        EncodingError::InvalidPath(inner)
        | EncodingError::InvalidVariant(VariantError::InvalidField(inner)) => match inner {
            SchemaError::UnknownType => Status::MetadataProofIncomplete,
            SchemaError::Malformed => Status::MetadataMalformed,
            SchemaError::MetadataMismatch => Status::RuntimeMetadataMismatch,
        },
        EncodingError::InvalidVariant(VariantError::InvalidType(query)) => match query {
            QueryError::UnknownType => Status::MetadataProofIncomplete,
            QueryError::Malformed => Status::MetadataMalformed,
        },
        EncodingError::InvalidVariant(VariantError::InvalidVariant(ViewError::Malformed)) => {
            Status::MetadataMalformed
        }
        EncodingError::InvalidVariant(
            VariantError::MetadataMismatch | VariantError::MissingVariant,
        ) => Status::RuntimeMetadataMismatch,
        EncodingError::InvalidVariant(VariantError::NestingTooDeep) => {
            Status::MetadataNestingTooDeep
        }
    }
}

/// The status of relations that are not found.
pub(crate) const fn relation(failure: RelationError) -> Status {
    match failure {
        RelationError::Malformed | RelationError::InvalidField => Status::MetadataMalformed,
        RelationError::UnknownType | RelationError::MetadataMismatch => {
            Status::RuntimeMetadataMismatch
        }
        RelationError::NestingTooDeep => Status::MetadataNestingTooDeep,
        RelationError::InvalidCursor | RelationError::Overflow | RelationError::InvalidInput => {
            Status::InvalidArgument
        }
    }
}

/// The status of a proof that does not verify.
pub(crate) const fn proof(failure: ProofError) -> Status {
    match failure {
        ProofError::ProofMalformed
        | ProofError::DuplicateLeaf
        | ProofError::DuplicateExtensionIdentifier
        | ProofError::MissingLeaf
        | ProofError::ProofGeometryMismatch
        | ProofError::InvalidEnvelope
        | ProofError::Malformed
        | ProofError::InvalidField
        | ProofError::SpecVersionMismatch => Status::MetadataMalformed,
        ProofError::IncompleteProof => Status::MetadataProofIncomplete,
        ProofError::ScratchTooSmall => Status::InsufficientScratch,
        ProofError::NestingTooDeep => Status::MetadataNestingTooDeep,
        ProofError::MetadataHashMismatch => Status::MetadataHashMismatch,
        ProofError::TooLarge | ProofError::InvalidCursor => Status::InvalidArgument,
    }
}

/// The status of a preimage whose proof value does not verify: a call that is not one value of its
/// type reports as a malformed runtime call.
pub(crate) const fn value(failure: ProofError) -> Status {
    match failure {
        ProofError::Malformed | ProofError::InvalidField => Status::RuntimeEncodeMismatch,
        ProofError::ProofMalformed
        | ProofError::DuplicateLeaf
        | ProofError::DuplicateExtensionIdentifier
        | ProofError::MissingLeaf
        | ProofError::ProofGeometryMismatch
        | ProofError::InvalidEnvelope
        | ProofError::SpecVersionMismatch
        | ProofError::IncompleteProof
        | ProofError::ScratchTooSmall
        | ProofError::NestingTooDeep
        | ProofError::MetadataHashMismatch
        | ProofError::TooLarge
        | ProofError::InvalidCursor => proof(failure),
    }
}

/// The status of a schema check.
pub(crate) const fn schema(failure: SchemaError) -> Status {
    match failure {
        SchemaError::Malformed => Status::MetadataMalformed,
        SchemaError::UnknownType | SchemaError::MetadataMismatch => Status::RuntimeMetadataMismatch,
    }
}

/// The status of a mortality that is not bound.
pub(crate) const fn mortality(failure: MortalityError) -> Status {
    match failure {
        MortalityError::InvalidProof(inner)
        | MortalityError::InvalidGenesis(GenesisError::InvalidProof(inner)) => proof(inner),
        MortalityError::InvalidType(inner)
        | MortalityError::InvalidGenesis(GenesisError::InvalidType(inner)) => schema(inner),
        MortalityError::Malformed => Status::MetadataMalformed,
        MortalityError::MetadataMismatch
        | MortalityError::InvalidGenesis(
            GenesisError::MissingExtension | GenesisError::MetadataMismatch,
        ) => Status::RuntimeMetadataMismatch,
        MortalityError::InvalidInput => Status::InvalidArgument,
        MortalityError::GenesisHashMismatch => Status::SubtensorGenesisHashMismatch,
        MortalityError::InvalidIndex(index) => match index {
            IndexError::Overflow => Status::InvalidArgument,
            IndexError::InsufficientWorkspace => Status::InsufficientScratch,
            IndexError::InvalidProofNodeLengths => Status::MetadataMalformed,
        },
        MortalityError::InvalidHeader(inner) => header(inner),
    }
}

/// The status of a header that is not bound.
pub(crate) const fn header(failure: HeaderError) -> Status {
    match failure {
        HeaderError::Malformed
        | HeaderError::InvalidUpgrade(LookupError::Proof(
            TrieError::Malformed | TrieError::ProofNodeMissing | TrieError::InvalidProofNodeLengths,
        )) => Status::MetadataMalformed,
        HeaderError::BlockHashMismatch => Status::SubtensorBlockHashMismatch,
        HeaderError::EraBirthMismatch => Status::SubtensorEraBirthMismatch,
        HeaderError::MetadataMismatch => Status::RuntimeMetadataMismatch,
        HeaderError::InvalidUpgrade(LookupError::Absent) => Status::MetadataStorageAbsent,
        HeaderError::InvalidUpgrade(LookupError::Proof(TrieError::Overflow)) => {
            Status::InvalidArgument
        }
    }
}

/// The status of a preimage that does not belong to the transaction.
pub(crate) const fn preimage(failure: PreimageError) -> Status {
    match failure {
        PreimageError::ForeignMetadata => Status::SubtensorCallPreimageMetadataMismatch,
        PreimageError::SyntheticCallType => Status::RuntimeMetadataMismatch,
        PreimageError::NotRuntimeCall => Status::SubtensorCallPreimageRootMismatch,
    }
}

/// The status of two preimages that are not distinct.
pub(crate) const fn distinct(failure: DistinctError) -> Status {
    match failure {
        DistinctError::PreimageDuplicate => Status::SubtensorCallPreimageDuplicate,
        DistinctError::PreimageHashCollision => Status::SubtensorCallPreimageHashCollision,
    }
}

/// The status of a signature that does not sign the transaction.
pub(crate) const fn signing(failure: SigningError) -> Status {
    match failure {
        SigningError::TooLarge => Status::RuntimeEncodeMismatch,
        SigningError::InvalidSignature => Status::CryptoVerificationFailed,
    }
}

/// The status of a signed extrinsic that is not written in place.
pub(crate) const fn in_place(failure: InPlaceError) -> Status {
    match failure {
        InPlaceError::StagingMismatch | InPlaceError::OutsideOutput => Status::InvalidArgument,
        InPlaceError::TooLarge => Status::RuntimeEncodeMismatch,
        InPlaceError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}
