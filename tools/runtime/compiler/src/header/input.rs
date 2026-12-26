//! The input declarations: each operation's parameter fields, and the declarations of the
//! dynamic types with a path an input reaches.
use metadata::registry::variant::Variant;
use metadata::registry::{TypeDef, TypeId};

use crate::growth;
use crate::header::dynamic::{self, Role};
use crate::header::layout::{Field, Struct};
use crate::header::spelling::{self, Lowering, Member};
use crate::header::view::DynamicName;
use crate::header::{self, LowerError, fixed};
use crate::model::operation::{Operation, OperationDefinition, OperationKind, Parameter};
use crate::names::Case;

/// Returns whether an operation of `kind` has an input declaration.
pub(crate) const fn has_input_declaration(kind: OperationKind) -> bool {
    match kind {
        OperationKind::Call
        | OperationKind::Storage
        | OperationKind::RuntimeApi
        | OperationKind::ViewFunction
        | OperationKind::Extension => true,
        OperationKind::Constant
        | OperationKind::Event
        | OperationKind::PalletError
        | OperationKind::CustomValue
        | OperationKind::Extrinsic => false,
    }
}

/// Appends the input declaration of the `ordinal`-th parameter of type `id`, named by the
/// first operation that has one.
pub(crate) fn append_input_declaration(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    id: TypeId,
    ordinal: usize,
) -> Result<DynamicName, LowerError> {
    let _ = spelling::require(lowering, id)?;
    for operation in &lowering.model.operations {
        if !has_input_declaration(operation.kind()) {
            continue;
        }
        let parameters = operation.input_parameters().map_err(spelling::model_error)?;
        let Some((index, parameter)) =
            parameters.iter().enumerate().filter(|(_, parameter)| parameter.ty == id).nth(ordinal)
        else {
            continue;
        };
        let parameter_name = spelling::parameter_name(parameter.name, index);
        let name = if lowering.model.path_owner(id).is_some() {
            spelling::type_name(lowering, id)?
        } else {
            let base = format!(
                "{}{}",
                spelling::operation_type_base(lowering, &operation.name)?,
                spelling::spell(&parameter_name, Case::Pascal)?
            );
            spelling::append_role(&base, &parameter_name, "Input")?
        };
        let source = format!(
            "{}.{}.{}",
            spelling::text(operation.name.namespace),
            spelling::text(operation.name.operation),
            spelling::text(&parameter_name)
        );
        return dynamic::append(
            lowering,
            declarations,
            id,
            DynamicName::plain(name),
            &source,
            Role::Input,
        );
    }
    Err(LowerError::Malformed)
}

/// Returns whether `variant` of the enum `id` is a call of the outer call enum: `id` is the
/// one field of a pallet of the outer call, and a call of that pallet has the variant's
/// index and field types.
pub(crate) fn is_call_variant(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    variant: &Variant<'_>,
) -> Result<bool, LowerError> {
    let _ = spelling::require(lowering, id)?;
    if lowering.model.path_owner(id).is_none() {
        return Ok(false);
    }
    let TypeDef::Variant(pallets) =
        spelling::require(lowering, lowering.model.outer_call)?.source.type_def
    else {
        return Ok(false);
    };
    let canonical = lowering.model.canonical_id(id);
    for pallet in &pallets {
        let pallet = pallet.map_err(|_failure| LowerError::Malformed)?;
        let [field] = spelling::members(&pallet.fields)?[..] else { continue };
        if lowering.model.canonical_id(field.ty) == canonical
            && has_call(lowering, pallet.index, variant)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns whether the pallet `pallet` has a call with the index and field types of
/// `variant`.
pub(crate) fn has_call(
    lowering: &Lowering<'_, '_>,
    pallet: u8,
    variant: &Variant<'_>,
) -> Result<bool, LowerError> {
    let fields = spelling::members(&variant.fields)?;
    for operation in &lowering.model.operations {
        let OperationDefinition::Call { indices, parameters } = &operation.definition else {
            continue;
        };
        let same_index = indices.pallet == pallet && indices.call == variant.index;
        if same_index && same_types(parameters, &fields) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns whether `parameters` and `fields` have the same types in order.
fn same_types(parameters: &[Parameter<'_>], fields: &[Member<'_>]) -> bool {
    if parameters.len() != fields.len() {
        return false;
    }
    // reason: the lengths are equal.
    parameters.iter().zip(fields).all(|(parameter, field)| parameter.ty == field.ty)
}

/// Returns the fields of the input declaration of `operation`.
pub(crate) fn parameter_fields(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    operation: &Operation<'_>,
) -> Result<Vec<Field>, LowerError> {
    let parameters = operation.input_parameters().map_err(spelling::model_error)?;
    let mut fields = Vec::new();
    for (index, parameter) in parameters.iter().enumerate() {
        if !spelling::carries_data(lowering, parameter.ty)? {
            continue;
        }
        let ty = spelling::require(lowering, parameter.ty)?;
        let name = spelling::parameter_name(parameter.name, index);
        let field = if ty.fixed_size.is_some()
            || fixed::direct_compact_scalar(lowering, ty)?.is_some()
        {
            fixed::field(lowering, parameter.ty, &name, 1)?.ok_or(LowerError::Malformed)?
        } else {
            let ordinal =
                parameters.iter().take(index).filter(|earlier| earlier.ty == parameter.ty).count();
            let input = append_input_declaration(lowering, declarations, parameter.ty, ordinal)?;
            dynamic::named_dynamic_field(ty, &name, &input.ty, None, Role::Input)?
        };
        growth::push(&mut fields, field, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    }
    Ok(fields)
}

/// Returns the input declarations of the outer call, when it has no path, and of every
/// dynamic type with a path that an input reaches.
pub(crate) fn types(lowering: &Lowering<'_, '_>) -> Result<Vec<Struct>, LowerError> {
    let mut declarations = Vec::new();
    let _ = spelling::require(lowering, lowering.model.outer_call)?;
    if lowering.model.path_owner(lowering.model.outer_call).is_none() {
        let name = format!("{}ExtrinsicCallInput", lowering.runtime_name.type_prefix);
        let _: DynamicName = dynamic::append(
            lowering,
            &mut declarations,
            lowering.model.outer_call,
            DynamicName::plain(name),
            "extrinsic.call",
            Role::Input,
        )?;
    }
    for ty in &lowering.model.types {
        if ty.fixed_size.is_some() || !ty.has_path() || !ty.reachable_from_input {
            continue;
        }
        let _: DynamicName = dynamic::append(
            lowering,
            &mut declarations,
            ty.source.type_id,
            DynamicName::plain(spelling::type_name(lowering, ty.source.type_id)?),
            &spelling::rendered_path(&ty.path),
            Role::Input,
        )?;
    }
    Ok(declarations)
}
