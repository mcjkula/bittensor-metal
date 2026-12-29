//! The operations of a model: what a metadata declares that a caller encodes or decodes.
use core::slice;

use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::registry::TypeId;

use crate::model::{self, ModelError};

/// The transaction extensions whose implicit value is a runtime version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImplicitVersion {
    /// `CheckSpecVersion`.
    SpecVersion,
    /// `CheckTxVersion`.
    TransactionVersion,
}

impl ImplicitVersion {
    /// Returns the version an extension `identifier` signs, if it signs one.
    pub const fn try_from_identifier(identifier: &[u8]) -> Option<Self> {
        match identifier {
            b"CheckSpecVersion" => Some(Self::SpecVersion),
            b"CheckTxVersion" => Some(Self::TransactionVersion),
            _ => None,
        }
    }
}

/// The two names of an operation: its pallet, API or family, and its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationName<'metadata> {
    /// The pallet, runtime API or family.
    pub namespace: &'metadata [u8],
    /// The operation within it.
    pub operation: &'metadata [u8],
}

/// One parameter of an operation: its upstream name, if it has one, and its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parameter<'metadata> {
    /// The upstream name.
    pub name: Option<&'metadata [u8]>,
    /// The type.
    pub ty: TypeId,
}

const _: () =
    assert!(size_of::<Parameter<'_>>() == 24, "a parameter is an optional name and a type id");

/// The pallet and call indices a call is encoded with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallIndex {
    /// The pallet index.
    pub pallet: u8,
    /// The call index within the pallet.
    pub call: u8,
}

/// The tags a signed extrinsic writes for its address and for each signature scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedTags {
    /// The tag of `MultiAddress::Id`.
    pub address: u8,
    /// The tag of `MultiAddress::Raw`, when `MultiAddress` declares it.
    pub raw_address: Option<u8>,
    /// The tags of the ed25519, sr25519 and ECDSA signatures, in that order.
    pub signatures: [u8; model::SIGNATURE_SCHEMES],
}

/// What one operation is, with the facts of its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationDefinition<'metadata> {
    /// A call of a pallet.
    Call {
        /// Its indices.
        indices: CallIndex,
        /// Its fields.
        parameters: Vec<Parameter<'metadata>>,
    },
    /// A constant of a pallet.
    Constant {
        /// Its type.
        output: TypeId,
        /// Its encoded value.
        value: &'metadata [u8],
    },
    /// A custom value of the metadata.
    CustomValue {
        /// Its type.
        output: TypeId,
        /// Its encoded value.
        value: &'metadata [u8],
    },
    /// The event enum of a pallet.
    Event {
        /// Its type.
        output: TypeId,
    },
    /// A transaction extension.
    Extension {
        /// The explicit and the implicit value.
        parameters: Vec<Parameter<'metadata>>,
        /// The runtime version the implicit value is, for the two version extensions.
        implicit_version: Option<ImplicitVersion>,
    },
    /// The extrinsic of the runtime.
    Extrinsic {
        /// The extrinsic versions the runtime accepts.
        supported_versions: &'metadata [u8],
        /// The address, the call and the signature.
        parameters: Vec<Parameter<'metadata>>,
        /// The tags of the signed encoding.
        tags: SignedTags,
    },
    /// The error enum of a pallet.
    PalletError {
        /// Its type.
        output: TypeId,
    },
    /// A method of a runtime API.
    RuntimeApi {
        /// Its parameters.
        parameters: Vec<Parameter<'metadata>>,
        /// Its result type.
        output: TypeId,
    },
    /// A storage entry of a pallet.
    Storage {
        /// One parameter per key part.
        parameters: Vec<Parameter<'metadata>>,
        /// The stored type.
        output: TypeId,
        /// The hashed pallet and entry prefix.
        prefix: [u8; model::STORAGE_PREFIX_BYTES],
        /// One hasher per key part.
        hashers: Vec<StorageHasher>,
    },
    /// A view function of a pallet.
    ViewFunction {
        /// Its parameters.
        parameters: Vec<Parameter<'metadata>>,
        /// Its result type.
        output: TypeId,
        /// The query id the call carries.
        query_id: &'metadata [u8],
    },
}

/// The kind of an operation, without its facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OperationKind {
    /// A call.
    Call,
    /// A storage entry.
    Storage,
    /// A constant.
    Constant,
    /// An event enum.
    Event,
    /// An error enum.
    PalletError,
    /// A runtime API method.
    RuntimeApi,
    /// A view function.
    ViewFunction,
    /// A custom value.
    CustomValue,
    /// The extrinsic.
    Extrinsic,
    /// A transaction extension.
    Extension,
}

/// One reachable operation of the runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation<'metadata> {
    /// Its names.
    pub name: OperationName<'metadata>,
    /// What it is.
    pub definition: OperationDefinition<'metadata>,
}

impl<'metadata> Operation<'metadata> {
    /// Returns the kind of the operation.
    pub const fn kind(&self) -> OperationKind {
        match self.definition {
            OperationDefinition::Call { indices: _, parameters: _ } => OperationKind::Call,
            OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ } => {
                OperationKind::Storage
            }
            OperationDefinition::Constant { output: _, value: _ } => OperationKind::Constant,
            OperationDefinition::Event { output: _ } => OperationKind::Event,
            OperationDefinition::PalletError { output: _ } => OperationKind::PalletError,
            OperationDefinition::RuntimeApi { parameters: _, output: _ } => {
                OperationKind::RuntimeApi
            }
            OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {
                OperationKind::ViewFunction
            }
            OperationDefinition::CustomValue { output: _, value: _ } => OperationKind::CustomValue,
            OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ } => {
                OperationKind::Extrinsic
            }
            OperationDefinition::Extension { parameters: _, implicit_version: _ } => {
                OperationKind::Extension
            }
        }
    }

    /// Returns the parameters of the operation, in metadata order.
    pub fn parameters(&self) -> &[Parameter<'metadata>] {
        match &self.definition {
            OperationDefinition::Call { parameters, indices: _ }
            | OperationDefinition::Storage { parameters, output: _, prefix: _, hashers: _ }
            | OperationDefinition::RuntimeApi { parameters, output: _ }
            | OperationDefinition::ViewFunction { parameters, output: _, query_id: _ }
            | OperationDefinition::Extrinsic { parameters, supported_versions: _, tags: _ }
            | OperationDefinition::Extension { parameters, implicit_version: _ } => parameters,
            OperationDefinition::Constant { output: _, value: _ }
            | OperationDefinition::Event { output: _ }
            | OperationDefinition::PalletError { output: _ }
            | OperationDefinition::CustomValue { output: _, value: _ } => &[],
        }
    }

    /// Returns the type the operation decodes, if it decodes one.
    pub const fn output(&self) -> Option<TypeId> {
        match self.definition {
            OperationDefinition::Storage { output, parameters: _, prefix: _, hashers: _ }
            | OperationDefinition::Constant { output, value: _ }
            | OperationDefinition::RuntimeApi { output, parameters: _ }
            | OperationDefinition::ViewFunction { output, parameters: _, query_id: _ }
            | OperationDefinition::CustomValue { output, value: _ }
            | OperationDefinition::Event { output }
            | OperationDefinition::PalletError { output } => Some(output),
            OperationDefinition::Call { indices: _, parameters: _ }
            | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
            | OperationDefinition::Extension { parameters: _, implicit_version: _ } => None,
        }
    }

    /// Returns the parameters a caller supplies: a version extension's implicit value is the
    /// runtime's own, so only its explicit value remains.
    pub fn input_parameters(&self) -> Result<&[Parameter<'metadata>], ModelError> {
        if let OperationDefinition::Extension { parameters, implicit_version: Some(_) } =
            &self.definition
        {
            let [explicit, _] = parameters.as_slice() else { return Err(ModelError::Malformed) };
            return Ok(slice::from_ref(explicit));
        }
        Ok(self.parameters())
    }
}
