//! The operations a metadata declares, read in metadata order.
//!
//! Per pallet its calls, storage
//! entries, constants, event, error and view functions; then the extrinsic, its transaction
//! extensions, the runtime APIs and the custom values.

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::{
    MethodParam, Pallet, StorageEntry, StorageEntryType, StorageHasher,
};
use bittensor_metadata::query::{self, KeyTypes};
use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::sequence::Counted;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::storage;
use bittensor_metadata::value::{WalkError, walk};
use bittensor_runtime::encoding::{self, EncodingError};

use crate::growth::{self, GrowError};
use crate::model::operation::{
    CallIndex, ImplicitVersion, Operation, OperationDefinition, OperationName, Parameter,
    SignedTags,
};
use crate::{cast, model};

/// Most operations a model holds.
pub const MAX_OPERATIONS: usize = 1 << 16;

/// Most parameters one operation has.
pub const MAX_PARAMETERS: usize = 1 << 16;

/// The extrinsic version every generated signing operation encodes.
const SIGNED_EXTRINSIC_VERSION: u8 = 4;

/// Reasons the operations of a metadata are not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstructionError {
    /// The address or signature type gives no signed encoding; the inner error says why.
    Encoding(EncodingError),
    /// A collection did not grow; the inner error says why.
    Growth(GrowError),
    /// An item is unreadable, a parameter list is shorter than its count, a pallet's calls are
    /// not an enum, a storage key does not split into its hashers' parts, or a version extension
    /// is not unit with an implicit `u32`.
    Malformed,
    /// The metadata has no outer call type.
    MissingOuterCall,
    /// The metadata does not answer a lookup; the inner error says why.
    Query(QueryError),
    /// The extrinsic does not support version 4.
    UnsupportedExtrinsicVersion,
    /// A constant or custom value is not one value of its type; the inner error says why.
    Value(WalkError),
}

/// The operations of a metadata and its outer call type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collected<'metadata> {
    /// The operations, in metadata order.
    pub operations: Vec<Operation<'metadata>>,
    /// The outer call type.
    pub outer_call: TypeId,
}

/// The operations read so far.
#[derive(Debug)]
struct Builder<'reader, 'metadata> {
    /// The metadata.
    metadata: &'reader Metadata<'metadata>,
    /// The operations, in metadata order.
    operations: Vec<Operation<'metadata>>,
}

impl<'metadata> Builder<'_, 'metadata> {
    /// Appends one operation.
    fn add(
        &mut self,
        name: &OperationName<'metadata>,
        definition: OperationDefinition<'metadata>,
    ) -> Result<(), ConstructionError> {
        let operation = Operation { name: *name, definition };
        growth::push(&mut self.operations, operation, MAX_OPERATIONS)
            .map_err(ConstructionError::Growth)
    }

    /// Reads the calls, storage entries, constants, event, error and view functions of `pallet`.
    fn pallet(&mut self, pallet: &Pallet<'metadata>) -> Result<(), ConstructionError> {
        if let Some(calls_ty) = pallet.calls_ty {
            let definition =
                self.metadata.resolve_definition(calls_ty).map_err(ConstructionError::Query)?;
            let TypeDef::Variant(calls) = definition else {
                return Err(ConstructionError::Malformed);
            };
            for call in calls.iter() {
                let call = call.map_err(unreadable)?;
                let name = OperationName { namespace: pallet.name, operation: call.name };
                let indices = CallIndex { pallet: pallet.index, call: call.index };
                let parameters = field_parameters(&call.fields)?;
                self.add(&name, OperationDefinition::Call { indices, parameters })?;
            }
        }
        if let Some(entries) = pallet.storage {
            for entry in &entries.entries {
                self.storage(pallet.name, entries.prefix, &entry.map_err(unreadable)?)?;
            }
        }
        for constant in &pallet.constants {
            let constant = constant.map_err(unreadable)?;
            walk::validate(self.metadata, constant.ty, constant.value)
                .map_err(ConstructionError::Value)?;
            let name = OperationName { namespace: pallet.name, operation: constant.name };
            self.add(
                &name,
                OperationDefinition::Constant { output: constant.ty, value: constant.value },
            )?;
        }
        if let Some(output) = pallet.event_ty {
            let name = OperationName { namespace: pallet.name, operation: b"Event" };
            self.add(&name, OperationDefinition::Event { output })?;
        }
        if let Some(output) = pallet.error_ty {
            let name = OperationName { namespace: pallet.name, operation: b"Error" };
            self.add(&name, OperationDefinition::PalletError { output })?;
        }
        for function in &pallet.view_functions {
            let function = function.map_err(unreadable)?;
            let parameters = method_parameters(&function.params)?;
            let name = OperationName { namespace: pallet.name, operation: function.name };
            let output = function.output_ty;
            let query_id = function.query_id;
            self.add(&name, OperationDefinition::ViewFunction { parameters, output, query_id })?;
        }
        Ok(())
    }

    /// Reads one storage entry of the pallet `pallet_name` whose storage prefix is `prefix`.
    fn storage(
        &mut self,
        pallet_name: &'metadata [u8],
        prefix: &'metadata [u8],
        entry: &StorageEntry<'metadata>,
    ) -> Result<(), ConstructionError> {
        let mut encoded_prefix = [0_u8; model::STORAGE_PREFIX_BYTES];
        let written = storage::write_hashed_key_prefix(prefix, entry.name, &mut encoded_prefix);
        if written != Some(model::STORAGE_PREFIX_BYTES) {
            return Err(ConstructionError::Malformed);
        }
        let name = OperationName { namespace: pallet_name, operation: entry.name };
        let (parameters, hashers, output) = match entry.ty {
            StorageEntryType::Plain(output) => (Vec::new(), Vec::new(), output),
            StorageEntryType::Map(map) => {
                let mut hashers = growth::with_room(map.hashers.len(), MAX_PARAMETERS)
                    .map_err(ConstructionError::Growth)?;
                for &index in map.hashers {
                    let hasher =
                        StorageHasher::try_from_index(index).ok_or(ConstructionError::Malformed)?;
                    growth::push(&mut hashers, hasher, MAX_PARAMETERS)
                        .map_err(ConstructionError::Growth)?;
                }
                let parts = query::key_fields(self.metadata, map.key_ty, map.hashers.len())
                    .map_err(ConstructionError::Query)?;
                (key_parameters(&parts, map.hashers.len())?, hashers, map.value_ty)
            }
        };
        self.add(
            &name,
            OperationDefinition::Storage { parameters, output, prefix: encoded_prefix, hashers },
        )
    }

    /// Reads the extrinsic and its transaction extensions.
    fn extrinsic(&mut self) -> Result<(), ConstructionError> {
        let header = self.metadata.extrinsic_header().map_err(ConstructionError::Query)?;
        if !header.supported_versions.contains(&SIGNED_EXTRINSIC_VERSION) {
            return Err(ConstructionError::UnsupportedExtrinsicVersion);
        }
        let signed = encoding::signed(self.metadata, header.address_ty, header.signature_ty)
            .map_err(ConstructionError::Encoding)?;
        let parameters = fixed_parameters([
            Parameter { name: Some(b"address"), ty: header.address_ty },
            Parameter { name: Some(b"call"), ty: header.call_ty },
            Parameter { name: Some(b"signature"), ty: header.signature_ty },
        ])?;
        let raw_address = encoding::raw_address_tag_of(self.metadata, header.address_ty)
            .map_err(ConstructionError::Encoding)?;
        let tags = SignedTags {
            address: signed.address,
            raw_address,
            signatures: [signed.ed25519, signed.sr25519, signed.ecdsa],
        };
        let name = OperationName { namespace: b"Runtime", operation: b"Extrinsic" };
        let supported_versions = header.supported_versions;
        self.add(&name, OperationDefinition::Extrinsic { supported_versions, parameters, tags })?;
        let Ok(mut extensions) = self.metadata.transaction_extension_cursor() else {
            return Err(ConstructionError::UnsupportedExtrinsicVersion);
        };
        // Bound: the cursor reads each declared extension once and then ends.
        while let Some(extension) = extensions.next(self.metadata).map_err(unreadable)? {
            self.extension(extension.identifier, extension.ty, extension.implicit)?;
        }
        Ok(())
    }

    /// Reads one transaction extension.
    fn extension(
        &mut self,
        identifier: &'metadata [u8],
        ty: TypeId,
        implicit: TypeId,
    ) -> Result<(), ConstructionError> {
        let implicit_version = ImplicitVersion::try_from_identifier(identifier);
        if implicit_version.is_some() {
            walk::validate(self.metadata, ty, &[])
                .map_err(|_rejected| ConstructionError::Malformed)?;
            let definition =
                self.metadata.resolve_definition(implicit).map_err(ConstructionError::Query)?;
            if definition != TypeDef::Primitive(Primitive::U32) {
                return Err(ConstructionError::Malformed);
            }
        }
        let parameters = fixed_parameters([
            Parameter { name: Some(b"value"), ty },
            Parameter { name: Some(b"implicit"), ty: implicit },
        ])?;
        let name = OperationName { namespace: b"Extrinsic", operation: identifier };
        self.add(&name, OperationDefinition::Extension { parameters, implicit_version })
    }
}

/// Reads the operations of `metadata` in metadata order.
pub fn collect<'metadata>(
    metadata: &Metadata<'metadata>,
) -> Result<Collected<'metadata>, ConstructionError> {
    let mut builder = Builder { metadata, operations: Vec::new() };
    let mut position: usize = 0;
    // Bound: the directory holds one record per pallet, and `pallet_at` ends past the last.
    while let Some(pallet) = metadata.pallet_at(position).map_err(ConstructionError::Query)? {
        builder.pallet(&pallet)?;
        position = position.checked_add(1).ok_or(ConstructionError::Malformed)?;
    }
    builder.extrinsic()?;
    let items = metadata.runtime_items().map_err(ConstructionError::Query)?;
    for runtime_api in &items.apis {
        let runtime_api = runtime_api.map_err(unreadable)?;
        for method in &runtime_api.methods {
            let method = method.map_err(unreadable)?;
            let parameters = method_parameters(&method.params)?;
            let name = OperationName { namespace: runtime_api.name, operation: method.name };
            let definition =
                OperationDefinition::RuntimeApi { parameters, output: method.output_ty };
            builder.add(&name, definition)?;
        }
    }
    for custom in &items.custom {
        let custom = custom.map_err(unreadable)?;
        walk::validate(metadata, custom.ty, custom.value).map_err(ConstructionError::Value)?;
        let name = OperationName { namespace: b"Custom", operation: custom.key };
        builder.add(
            &name,
            OperationDefinition::CustomValue { output: custom.ty, value: custom.value },
        )?;
    }
    Ok(Collected { operations: builder.operations, outer_call: items.outer.call })
}

/// Moves the parameters of an operation whose parameters the runtime does not declare.
fn fixed_parameters<const COUNT: usize>(
    parameters: [Parameter<'_>; COUNT],
) -> Result<Vec<Parameter<'_>>, ConstructionError> {
    let mut moved = growth::with_room(COUNT, MAX_PARAMETERS).map_err(ConstructionError::Growth)?;
    for parameter in parameters {
        growth::push(&mut moved, parameter, COUNT).map_err(ConstructionError::Growth)?;
    }
    Ok(moved)
}

/// Copies the fields of a call as its parameters.
fn field_parameters<'metadata>(
    fields: &Fields<'metadata>,
) -> Result<Vec<Parameter<'metadata>>, ConstructionError> {
    let count = cast::widen_u32_to_usize(fields.len());
    let mut parameters =
        growth::with_room(count, MAX_PARAMETERS).map_err(ConstructionError::Growth)?;
    for field in fields {
        let field = field.map_err(unreadable)?;
        let parameter = Parameter { name: field.name, ty: field.ty };
        growth::push(&mut parameters, parameter, count).map_err(ConstructionError::Growth)?;
    }
    Ok(parameters)
}

/// Copies the parameters of a runtime API method or view function.
fn method_parameters<'metadata>(
    params: &Counted<'metadata, MethodParam<'metadata>>,
) -> Result<Vec<Parameter<'metadata>>, ConstructionError> {
    let count = cast::widen_u32_to_usize(params.len());
    let mut parameters =
        growth::with_room(count, MAX_PARAMETERS).map_err(ConstructionError::Growth)?;
    for param in params {
        let param = param.map_err(unreadable)?;
        let parameter = Parameter { name: Some(param.name), ty: param.ty };
        growth::push(&mut parameters, parameter, count).map_err(ConstructionError::Growth)?;
    }
    Ok(parameters)
}

/// Copies the `count` parts of a storage key as parameters: a composite key keeps its field
/// names, and a single part or a tuple item has none.
fn key_parameters<'metadata>(
    parts: &KeyTypes<'metadata>,
    count: usize,
) -> Result<Vec<Parameter<'metadata>>, ConstructionError> {
    let mut parameters =
        growth::with_room(count, MAX_PARAMETERS).map_err(ConstructionError::Growth)?;
    match *parts {
        KeyTypes::Single(ty) => {
            growth::push(&mut parameters, Parameter { name: None, ty }, count)
                .map_err(ConstructionError::Growth)?;
        }
        KeyTypes::Fields(fields) => {
            for field in &fields {
                let field = field.map_err(unreadable)?;
                let parameter = Parameter { name: field.name, ty: field.ty };
                growth::push(&mut parameters, parameter, count)
                    .map_err(ConstructionError::Growth)?;
            }
        }
        KeyTypes::Items(items) => {
            for item in &items {
                let parameter = Parameter { name: None, ty: item.map_err(unreadable)? };
                growth::push(&mut parameters, parameter, count)
                    .map_err(ConstructionError::Growth)?;
            }
        }
    }
    if parameters.len() != count {
        return Err(ConstructionError::Malformed);
    }
    Ok(parameters)
}

/// Maps an unreadable item to a malformed operation.
const fn unreadable(_: ViewError) -> ConstructionError {
    ConstructionError::Malformed
}

#[cfg(test)]
mod tests {
    use bittensor_metadata::decode::census;

    use super::*;

    /// Returns the first type id whose definition is `primitive`.
    fn primitive_id(metadata: &Metadata<'_>, primitive: Primitive) -> TypeId {
        (0..metadata.type_count())
            .map(TypeId::new)
            .find(|&id| metadata.resolve_definition(id) == Ok(TypeDef::Primitive(primitive)))
            .unwrap()
    }

    #[test]
    fn known_version_extensions_require_unit_explicit_and_u32_implicit() {
        let mut workspace =
            vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
        let mut extensions = metadata.transaction_extension_cursor().unwrap();
        let mut unit = None;
        while let Some(extension) = extensions.next(&metadata).unwrap() {
            if extension.identifier == b"CheckSpecVersion" {
                unit = Some(extension.ty);
            }
        }
        let unit = unit.unwrap();
        let [u32_id, bool_id, u64_id] = [Primitive::U32, Primitive::Bool, Primitive::U64]
            .map(|primitive| primitive_id(&metadata, primitive));
        let mut builder = Builder { metadata: &metadata, operations: Vec::new() };
        for identifier in [b"CheckSpecVersion".as_slice(), b"CheckTxVersion"] {
            builder.extension(identifier, unit, u32_id).unwrap();
            let operation = builder.operations.last().unwrap();
            assert_eq!(operation.input_parameters().map(<[_]>::len), Ok(1));
            let count = builder.operations.len();
            assert_eq!(
                builder.extension(identifier, u32_id, u32_id),
                Err(ConstructionError::Malformed)
            );
            for implicit in [bool_id, u64_id] {
                assert_eq!(
                    builder.extension(identifier, unit, implicit),
                    Err(ConstructionError::Malformed)
                );
            }
            assert_eq!(builder.operations.len(), count);
        }
        builder.extension(b"Check_SpecVersion", u32_id, bool_id).unwrap();
        let ordinary = builder.operations.last().unwrap();
        assert!(matches!(
            ordinary.definition,
            OperationDefinition::Extension { implicit_version: None, parameters: _ }
        ));
        assert_eq!(ordinary.input_parameters().map(<[_]>::len), Ok(2));
    }

    #[test]
    fn the_operations_fill_to_their_limit_and_refuse_one_more() {
        let mut workspace =
            vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
        let mut builder = Builder { metadata: &metadata, operations: Vec::new() };
        let name = OperationName { namespace: b"Test", operation: b"Event" };
        for _ in 0..MAX_OPERATIONS {
            builder.add(&name, OperationDefinition::Event { output: TypeId::new(0) }).unwrap();
        }
        assert_eq!(
            builder.add(&name, OperationDefinition::Event { output: TypeId::new(0) }),
            Err(ConstructionError::Growth(GrowError::LimitReached))
        );
        assert_eq!(builder.operations.len(), MAX_OPERATIONS);
    }

    #[test]
    fn storage_keys_split_into_exactly_their_hashers_parts() {
        let ty = TypeId::new(0);
        let single = KeyTypes::Single(ty);
        assert_eq!(key_parameters(&single, 1).map(|parameters| parameters.len()), Ok(1));
        assert_eq!(key_parameters(&single, 2), Err(ConstructionError::Malformed));
        assert_eq!(
            key_parameters(&single, usize::MAX),
            Err(ConstructionError::Growth(GrowError::LimitReached))
        );
        assert_eq!(
            key_parameters(&single, MAX_PARAMETERS + 1),
            Err(ConstructionError::Growth(GrowError::LimitReached))
        );
        assert_eq!(key_parameters(&single, MAX_PARAMETERS), Err(ConstructionError::Malformed));
    }
}
