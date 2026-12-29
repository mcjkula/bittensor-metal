//! The admission of a model: what generated code assumes of it, checked at generation time.
//!
//! Every type a definition or operation names is in the model, scale-info names and tags are
//! distinct, and the operations agree with the types they read and the outer call they are
//! dispatched through.

extern crate alloc;

use alloc::collections::BTreeSet;

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::query;
use bittensor_metadata::registry::bits::BitSequenceFormat;
use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::variant::{Variant, Variants};
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_metadata::value::{WalkError, walk};
use bittensor_runtime::encoding::{self, EncodingError, SignedEncoding};

use crate::cast;
use crate::model::operation::{CallIndex, Operation, OperationDefinition, Parameter};
use crate::model::{self, Model, ModelError, analysis};
use crate::table::Table;

/// Number of possible `u8` variant discriminants.
const VARIANT_SLOTS: usize = 256;

/// The extrinsic version every generated signing operation encodes.
const SIGNED_EXTRINSIC_VERSION: u8 = 4;

/// Parameters of an extrinsic: the address, the call and the signature.
const EXTRINSIC_PARAMETERS: usize = 3;

/// Reasons a model is not admitted for generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    /// The parameters of a call differ in count from the fields of its pallet call variant.
    CallParameterCountMismatch {
        /// Index of the call among the operations.
        operation: usize,
    },
    /// A parameter of a call differs in name or type from the field of its pallet call variant.
    CallParameterMismatch {
        /// Index of the call among the operations.
        operation: usize,
        /// Position of the parameter.
        parameter: usize,
    },
    /// The model has more than one extrinsic operation.
    DuplicateExtrinsic {
        /// Index of the second extrinsic among the operations.
        operation: usize,
    },
    /// Two fields of one type have the same name.
    DuplicateFieldName {
        /// The type.
        ty: TypeId,
    },
    /// Two types of the model have the same source type id.
    DuplicateTypeId {
        /// The repeated id.
        ty: TypeId,
    },
    /// Two variants of one enum have the same tag.
    DuplicateVariantIndex {
        /// The enum.
        ty: TypeId,
        /// The repeated tag.
        index: u8,
    },
    /// Two variants of one enum have the same name.
    DuplicateVariantName {
        /// The enum.
        ty: TypeId,
    },
    /// The parameters and hashers of a storage entry differ in count.
    HasherCountMismatch {
        /// Index of the storage entry among the operations.
        operation: usize,
    },
    /// A bit sequence's store is not an unsigned integer or its order is not `Lsb0` or `Msb0`.
    InvalidBitSequence {
        /// The bit sequence type.
        ty: TypeId,
        /// Why the format is rejected.
        source: QueryError,
    },
    /// A transaction extension does not have exactly an explicit and an implicit value.
    InvalidExtensionParameters {
        /// Index of the extension among the operations.
        operation: usize,
    },
    /// The extrinsic does not have exactly an address, a call and a signature.
    InvalidExtrinsicParameters {
        /// Index of the extrinsic among the operations.
        operation: usize,
    },
    /// The fields of one type mix named and unnamed fields.
    InvalidFieldNaming {
        /// The type.
        ty: TypeId,
    },
    /// The outer call type is not an enum.
    InvalidOuterCall {
        /// The outer call type.
        ty: TypeId,
    },
    /// The pallet call type a pallet variant of the outer call wraps is not an enum.
    InvalidPalletCall {
        /// The pallet index.
        pallet: u8,
    },
    /// A pallet variant of the outer call does not wrap one unnamed field.
    InvalidPalletVariant {
        /// The pallet index.
        pallet: u8,
    },
    /// The address and signature types of the extrinsic give no signed encoding; the inner
    /// error says why.
    InvalidSignedEncoding(EncodingError),
    /// The implicit value of a version extension is not a `u32`; the inner error says why.
    InvalidVersionImplicit {
        /// Index of the extension among the operations.
        operation: usize,
        /// Why the type is rejected.
        source: SchemaError,
    },
    /// The explicit value of a version extension is not a unit; the inner error says why.
    InvalidVersionValue {
        /// Index of the extension among the operations.
        operation: usize,
        /// Why the empty value is rejected.
        source: WalkError,
    },
    /// A constant is not exactly one value of its type; the inner error says why.
    MalformedConstant {
        /// Index of the constant among the operations.
        operation: usize,
        /// Why the value is rejected.
        source: WalkError,
    },
    /// A custom value is not exactly one value of its type; the inner error says why.
    MalformedCustomValue {
        /// Index of the custom value among the operations.
        operation: usize,
        /// Why the value is rejected.
        source: WalkError,
    },
    /// The fields or variants of a type do not read; the inner error says why.
    MalformedType {
        /// The type.
        ty: TypeId,
        /// Why the type does not read.
        source: ModelError,
    },
    /// The outer call type the extrinsic names is not in the model.
    MissingOuterCall {
        /// The outer call type.
        ty: TypeId,
    },
    /// The call parameter of the extrinsic is not the outer call type.
    OuterCallMismatch {
        /// The type the call parameter names.
        ty: TypeId,
    },
    /// A call's index is absent from its pallet call enum.
    UnknownCall {
        /// The call's indices.
        indices: CallIndex,
    },
    /// A call's pallet index is absent from the outer call enum.
    UnknownPallet {
        /// The pallet index.
        pallet: u8,
    },
    /// A definition or an operation names a type the model does not hold.
    UnknownType {
        /// The type that is absent.
        ty: TypeId,
    },
    /// The extrinsic does not support version 4.
    UnsupportedExtrinsicVersion,
}

/// A model whose admission succeeded: the only input a generated target is rendered from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Admitted<'model, 'metadata>(&'model Model<'metadata>);

impl<'model, 'metadata> Admitted<'model, 'metadata> {
    /// Returns the admitted model.
    pub const fn model(self) -> &'model Model<'metadata> {
        self.0
    }
}

/// Checks what generated code assumes of `model`: first the type references, then the outer
/// call, the bit sequences and the operations against the types they read.
pub fn admit<'model, 'metadata>(
    model: &'model Model<'metadata>,
) -> Result<Admitted<'model, 'metadata>, AdmissionError> {
    admit_references(model)?;
    let table = model.table();
    let outer_call = outer_call(model)?;
    for ty in &model.types {
        if let TypeDef::BitSequence(bits) = ty.source.type_def {
            let _: BitSequenceFormat =
                query::bit_sequence_format(&table, bits).map_err(|source| {
                    AdmissionError::InvalidBitSequence { ty: ty.source.type_id, source }
                })?;
        }
    }
    for (index, operation) in model.operations.iter().enumerate() {
        admit_operation(model, index, operation, outer_call)?;
    }
    Ok(Admitted(model))
}

/// Checks that the source type ids are distinct, every type a definition or operation names is
/// in the model, and the fields and variants of every type are distinctly named.
fn admit_references(model: &Model<'_>) -> Result<(), AdmissionError> {
    let table = model.table();
    let mut children = Vec::new();
    for (index, ty) in model.types.iter().enumerate() {
        let owner = ty.source.type_id;
        if table.index(owner).map(cast::widen_u32_to_usize) != Some(index) {
            return match table.get(owner) {
                Some(other) if other.source.type_id == owner => {
                    Err(AdmissionError::DuplicateTypeId { ty: owner })
                }
                Some(_) | None => Err(AdmissionError::UnknownType { ty: owner }),
            };
        }
        children.clear();
        analysis::definition_children(&ty.source.type_def, &mut children)
            .map_err(|source| AdmissionError::MalformedType { ty: owner, source })?;
        require_types(&table, &children)?;
        match ty.source.type_def {
            TypeDef::Composite(fields) => admit_fields(owner, &fields)?,
            TypeDef::Variant(variants) => admit_variants(owner, &variants)?,
            TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {}
        }
    }
    for operation in &model.operations {
        let parameters = operation.parameters().iter().map(|parameter| parameter.ty);
        for ty in parameters.chain(operation.output()) {
            require_types(&table, &[ty])?;
        }
    }
    Ok(())
}

/// Requires every type of `ids` to be in `table`.
fn require_types(table: &Table<'_, '_>, ids: &[TypeId]) -> Result<(), AdmissionError> {
    match ids.iter().find(|&&id| table.index(id).is_none()) {
        Some(&ty) => Err(AdmissionError::UnknownType { ty }),
        None => Ok(()),
    }
}

/// Requires the fields of `owner` to be all named or all unnamed, and their names distinct.
fn admit_fields(owner: TypeId, fields: &Fields<'_>) -> Result<(), AdmissionError> {
    let mut first_named = None;
    let mut seen = BTreeSet::new();
    for field in fields.iter() {
        let field = field.map_err(|source| unreadable(owner, source))?;
        let named = field.name.is_some();
        if *first_named.get_or_insert(named) != named {
            return Err(AdmissionError::InvalidFieldNaming { ty: owner });
        }
        let Some(name) = field.name else { continue };
        if !seen.insert(name) {
            return Err(AdmissionError::DuplicateFieldName { ty: owner });
        }
    }
    Ok(())
}

/// Requires the tags and names of the variants of `owner` to be distinct, and the fields of each
/// variant to be admitted.
fn admit_variants(owner: TypeId, variants: &Variants<'_>) -> Result<(), AdmissionError> {
    let mut seen_indices = [false; VARIANT_SLOTS];
    let mut seen_names = BTreeSet::new();
    for variant in variants.iter() {
        let variant = variant.map_err(|source| unreadable(owner, source))?;
        let slot = seen_indices
            .get_mut(usize::from(variant.index))
            .ok_or(AdmissionError::DuplicateVariantIndex { ty: owner, index: variant.index })?;
        if *slot {
            return Err(AdmissionError::DuplicateVariantIndex { ty: owner, index: variant.index });
        }
        *slot = true;
        if !seen_names.insert(variant.name) {
            return Err(AdmissionError::DuplicateVariantName { ty: owner });
        }
        admit_fields(owner, &variant.fields)?;
    }
    Ok(())
}

/// Returns the outer call type of the one extrinsic operation, if the model has one.
fn outer_call(model: &Model<'_>) -> Result<Option<TypeId>, AdmissionError> {
    let mut found = None;
    for (index, operation) in model.operations.iter().enumerate() {
        if !matches!(
            operation.definition,
            OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
        ) {
            continue;
        }
        if found.is_some() {
            return Err(AdmissionError::DuplicateExtrinsic { operation: index });
        }
        if model.type_index(model.outer_call).is_none() {
            return Err(AdmissionError::MissingOuterCall { ty: model.outer_call });
        }
        found = Some(model.outer_call);
    }
    Ok(found)
}

/// Checks the operation at `index` against the types it reads and, for the extrinsic, every
/// call against the outer call enum.
fn admit_operation(
    model: &Model<'_>,
    index: usize,
    operation: &Operation<'_>,
    outer_call: Option<TypeId>,
) -> Result<(), AdmissionError> {
    let table = model.table();
    match &operation.definition {
        OperationDefinition::Storage { parameters, hashers, output: _, prefix: _ } => {
            if parameters.len() != hashers.len() {
                return Err(AdmissionError::HasherCountMismatch { operation: index });
            }
        }
        OperationDefinition::Extension { parameters, implicit_version } => {
            let [explicit, implicit] = parameters.as_slice() else {
                return Err(AdmissionError::InvalidExtensionParameters { operation: index });
            };
            if implicit_version.is_some() {
                walk::validate(&table, explicit.ty, &[]).map_err(|source| {
                    AdmissionError::InvalidVersionValue { operation: index, source }
                })?;
                schema::require_primitive(&table, implicit.ty, Primitive::U32).map_err(
                    |source| AdmissionError::InvalidVersionImplicit { operation: index, source },
                )?;
            }
        }
        OperationDefinition::Constant { output, value } => {
            walk::validate(&table, *output, value)
                .map_err(|source| AdmissionError::MalformedConstant { operation: index, source })?;
        }
        OperationDefinition::CustomValue { output, value } => {
            walk::validate(&table, *output, value).map_err(|source| {
                AdmissionError::MalformedCustomValue { operation: index, source }
            })?;
        }
        OperationDefinition::Extrinsic { supported_versions, parameters, tags: _ } => {
            if parameters.len() != EXTRINSIC_PARAMETERS {
                return Err(AdmissionError::InvalidExtrinsicParameters { operation: index });
            }
            if !supported_versions.contains(&SIGNED_EXTRINSIC_VERSION) {
                return Err(AdmissionError::UnsupportedExtrinsicVersion);
            }
            let [address, call, signature] = parameters.as_slice() else {
                return Err(AdmissionError::InvalidExtrinsicParameters { operation: index });
            };
            let _: SignedEncoding = encoding::signed(&table, address.ty, signature.ty)
                .map_err(AdmissionError::InvalidSignedEncoding)?;
            let _: Option<u8> = encoding::raw_address_tag_of(&table, address.ty)
                .map_err(AdmissionError::InvalidSignedEncoding)?;
            if Some(call.ty) != outer_call {
                return Err(AdmissionError::OuterCallMismatch { ty: call.ty });
            }
            admit_calls(model, call.ty)?;
        }
        OperationDefinition::Call { indices: _, parameters: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::RuntimeApi { parameters: _, output: _ }
        | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {}
    }
    Ok(())
}

/// Checks every call of `model` against the outer call enum `outer_call`: its pallet variant
/// wraps one unnamed pallet call enum, which has the call's index with the call's fields.
fn admit_calls(model: &Model<'_>, outer_call: TypeId) -> Result<(), AdmissionError> {
    let root =
        model.type_by_id(outer_call).ok_or(AdmissionError::MissingOuterCall { ty: outer_call })?;
    let TypeDef::Variant(pallets) = root.source.type_def else {
        return Err(AdmissionError::InvalidOuterCall { ty: outer_call });
    };
    for (index, operation) in model.operations.iter().enumerate() {
        let OperationDefinition::Call { indices, parameters } = &operation.definition else {
            continue;
        };
        let pallet = pallets
            .by_index(indices.pallet)
            .map_err(|source| unreadable(outer_call, source))?
            .ok_or(AdmissionError::UnknownPallet { pallet: indices.pallet })?;
        let pallet_call = pallet_call(&pallet)?;
        let TypeDef::Variant(calls) = model
            .type_by_id(pallet_call)
            .ok_or(AdmissionError::UnknownType { ty: pallet_call })?
            .source
            .type_def
        else {
            return Err(AdmissionError::InvalidPalletCall { pallet: indices.pallet });
        };
        let call = calls
            .by_index(indices.call)
            .map_err(|source| unreadable(pallet_call, source))?
            .ok_or(AdmissionError::UnknownCall { indices: *indices })?;
        admit_call_fields(index, pallet_call, &call, parameters)?;
    }
    Ok(())
}

/// Returns the pallet call enum the outer call variant `pallet` wraps in its one unnamed field.
fn pallet_call(pallet: &Variant<'_>) -> Result<TypeId, AdmissionError> {
    let invalid = AdmissionError::InvalidPalletVariant { pallet: pallet.index };
    let mut fields = pallet.fields.iter();
    let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return Err(invalid) };
    if field.name.is_some() {
        return Err(invalid);
    }
    Ok(field.ty)
}

/// Requires the parameters of the call at `operation` to be the fields of `call`, a variant of
/// the pallet call enum `pallet_call`, in name and type.
fn admit_call_fields(
    operation: usize,
    pallet_call: TypeId,
    call: &Variant<'_>,
    parameters: &[Parameter<'_>],
) -> Result<(), AdmissionError> {
    if usize::try_from(call.fields.len()) != Ok(parameters.len()) {
        return Err(AdmissionError::CallParameterCountMismatch { operation });
    }
    // reason: the call has exactly one field per parameter.
    for (position, (parameter, field)) in parameters.iter().zip(&call.fields).enumerate() {
        let field = field.map_err(|source| unreadable(pallet_call, source))?;
        if parameter.ty != field.ty || parameter.name != field.name {
            return Err(AdmissionError::CallParameterMismatch { operation, parameter: position });
        }
    }
    Ok(())
}

/// Maps an unreadable view of the type `ty` to its admission error.
const fn unreadable(ty: TypeId, source: ViewError) -> AdmissionError {
    AdmissionError::MalformedType { ty, source: model::unreadable(source) }
}
