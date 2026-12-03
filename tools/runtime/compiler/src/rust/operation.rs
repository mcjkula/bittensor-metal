//! The operations of the Rust target: the constants, decoded at generation, and the calls whose
//! every field has a fixed size, each with its C export.
extern crate alloc;

use alloc::collections::BTreeMap;

use metadata::depth::Depth;
use metadata::registry::TypeDef;

use crate::header::function::{Declaration, Function, Passing};
use crate::header::layout::Scalar;
use crate::header::{OperationNames, Target};
use crate::model::Model;
use crate::model::operation::{CallIndex, Operation, OperationDefinition};
use crate::rust::decode::optional;
use crate::rust::layout::{Element, Layouts, Place};
use crate::rust::literal::{self, Literal};
use crate::rust::naming::{self, ItemPath};
use crate::rust::{self, RenderError, member};
use crate::{cast, growth};

/// The module of the constants within each generated package.
pub const CONSTANTS: &str = "constants";

/// The module of the calls within each generated package.
pub const CALLS: &str = "calls";

/// The module of the view functions within each generated package.
pub(crate) const VIEW_FUNCTIONS: &str = "view_functions";

/// The value of one constant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstantKind {
    /// A value of zero bytes.
    Unit,
    /// A scalar.
    Scalar {
        /// Its C width.
        scalar: Scalar,
        /// The decoded value.
        literal: Literal,
    },
    /// A layout of the registry.
    Layout {
        /// The layout's index.
        index: usize,
        /// The decoded value.
        literal: Literal,
    },
    /// An option carrying a fixed payload when present.
    Optional {
        /// The native and C representation of the payload.
        element: Element,
        /// The present payload, when the metadata has one.
        literal: Option<Literal>,
    },
}

/// One constant of a pallet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constant {
    /// The module of the constant, below each package root.
    pub module: Vec<String>,
    /// `Pallet::Constant`, for doc comments.
    pub source: String,
    /// The pallet's upstream name, for doc comments.
    pub pallet: String,
    /// The C export that writes it.
    pub c_function: String,
    /// The value.
    pub value: ConstantKind,
}

const _: () = assert!(size_of::<Constant>() == 144, "a module, three names and a value");

/// One call of a pallet whose every field has a fixed size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The module of the call, below each package root.
    pub module: Vec<String>,
    /// `Pallet::call`, for doc comments.
    pub source: String,
    /// The pallet's upstream name, for doc comments.
    pub pallet: String,
    /// The C export that encodes it.
    pub c_function: String,
    /// The pallet index, then the call index.
    pub indices: [u8; 2],
    /// The layout of its arguments, when a field carries data.
    pub arguments: Option<usize>,
    /// The bytes of the encoded call.
    pub encoded_bytes: u32,
}

const _: () = assert!(size_of::<Call>() == 120, "a module, three names, indices and sizes");

/// The operations of the target, and the count of those this target does not yet render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operations {
    /// The constants.
    pub constants: Vec<Constant>,
    /// The calls of fixed size.
    pub calls: Vec<Call>,
    /// The C functions of the header that no item of the target exports.
    pub pending: usize,
}

/// Lowers the constants and the fixed calls of `model`, and declares each call's arguments in
/// `layouts`.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
) -> Result<Operations, RenderError> {
    let mut functions: BTreeMap<&str, &Function> = BTreeMap::new();
    for declaration in &target.declarations {
        if let Declaration::Function(function) = declaration {
            let _: Option<&Function> = functions.insert(function.name.as_str(), function);
        }
    }
    let mut operations = Operations { constants: Vec::new(), calls: Vec::new(), pending: 0 };
    let mut exported: usize = 0;
    // reason: the C target holds the names of each operation of the model, in order.
    for (operation, operation_names) in model.operations.iter().zip(&target.operations) {
        match &operation.definition {
            OperationDefinition::Constant { output, value } => {
                let output_index = model.type_index(*output).ok_or(RenderError::Malformed)?;
                if let Some(constant) = constant(
                    model,
                    target,
                    layouts,
                    operation,
                    operation_names,
                    cast::widen_u32_to_usize(output_index),
                    value,
                )? {
                    growth::push(&mut operations.constants, constant, rust::MAX_ITEMS)
                        .map_err(RenderError::Growth)?;
                    exported = exported.saturating_add(1);
                }
            }
            OperationDefinition::Call { indices, parameters: _ } => {
                if let Some(call) =
                    call(model, target, &functions, layouts, operation, operation_names, *indices)?
                {
                    growth::push(&mut operations.calls, call, rust::MAX_ITEMS)
                        .map_err(RenderError::Growth)?;
                    exported = exported.saturating_add(1);
                }
            }
            OperationDefinition::CustomValue { output: _, value: _ }
            | OperationDefinition::Event { output: _ }
            | OperationDefinition::Extension { parameters: _, implicit_version: _ }
            | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
            | OperationDefinition::PalletError { output: _ }
            | OperationDefinition::RuntimeApi { parameters: _, output: _ }
            | OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
            | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {}
        }
    }
    operations.pending = functions.len().saturating_sub(exported);
    Ok(operations)
}

/// Returns the module of `operation` in the family `family`: its pallet, then its own name.
pub(crate) fn module_path(
    family: &str,
    operation: &Operation<'_>,
) -> Result<Vec<String>, RenderError> {
    let namespace = naming::module_name(operation.name.namespace)?;
    let name = naming::module_name(operation.name.operation)?;
    let name = if family == CALLS && name == namespace { format!("{name}_call") } else { name };
    Ok(vec![String::from(family), namespace, name])
}

/// Returns `Pallet::operation` of `operation`.
pub(crate) fn source(operation: &Operation<'_>) -> String {
    format!(
        "{}::{}",
        naming::text(operation.name.namespace),
        naming::text(operation.name.operation)
    )
}

/// Returns the constant `operation` when its value is of a kind this target renders.
fn constant(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
    operation: &Operation<'_>,
    operation_names: &OperationNames,
    output_index: usize,
    encoded: &[u8],
) -> Result<Option<Constant>, RenderError> {
    let output = model.types.get(output_index).ok_or(RenderError::Malformed)?;
    let decoder = operation_names.output.as_ref().ok_or(RenderError::Malformed)?;
    let module = module_path(CONSTANTS, operation)?;
    let value = match (output.fixed_size, output.source.type_def) {
        (Some(0), _) => ConstantKind::Unit,
        (Some(_), TypeDef::Primitive(primitive)) if !output.has_path() => {
            let Some(scalar) = Scalar::of(primitive) else { return Ok(None) };
            let literal = whole(layouts, &Element::Scalar(scalar), encoded)?;
            ConstantKind::Scalar { scalar, literal }
        }
        (Some(bytes), _) => {
            let index = if let Some(index) = layouts.index(&decoder.ty) {
                index
            } else if target.fixed_types.iter().any(|decl| decl.name == decoder.ty) {
                rust::decode::value::lower_layout(
                    model,
                    target,
                    layouts,
                    &decoder.ty,
                    output.source.type_id,
                    &module,
                    bytes,
                )?
            } else {
                return Ok(None);
            };
            let literal = whole(layouts, &Element::Layout(index), encoded)?;
            ConstantKind::Layout { index, literal }
        }
        (None, _) if decoder.ty.is_empty() && encoded.is_empty() => ConstantKind::Unit,
        (None, _) => {
            let id = output.source.type_id;
            let Some(element) = optional::element(model, target, layouts, id, &decoder.ty)? else {
                return Ok(None);
            };
            let literal = match encoded {
                [0] => None,
                [1, rest @ ..] => Some(whole(layouts, &element, rest)?),
                _ => return Err(RenderError::Malformed),
            };
            ConstantKind::Optional { element, literal }
        }
    };
    Ok(Some(Constant {
        module,
        source: source(operation),
        pallet: naming::text(operation.name.namespace),
        c_function: decoder.function.clone(),
        value,
    }))
}

/// Decodes the value of `element` from all of `encoded`.
fn whole(layouts: &Layouts, element: &Element, encoded: &[u8]) -> Result<Literal, RenderError> {
    let (value, rest) = literal::decode(layouts, element, None, encoded, Depth::ROOT)?;
    if !rest.is_empty() {
        return Err(RenderError::Malformed);
    }
    Ok(value)
}

/// Returns the call `operation` when its C encoder writes a fixed number of bytes.
fn call(
    model: &Model<'_>,
    target: &Target<'_>,
    functions: &BTreeMap<&str, &Function>,
    layouts: &mut Layouts,
    operation: &Operation<'_>,
    operation_names: &OperationNames,
    indices: CallIndex,
) -> Result<Option<Call>, RenderError> {
    let input = operation_names.input.as_ref().ok_or(RenderError::Malformed)?;
    let function = functions.get(input.function.as_str()).ok_or(RenderError::Malformed)?;
    let Some(extent) = function
        .parameters
        .iter()
        .filter_map(|parameter| match &parameter.passing {
            Passing::Array { extent } => Some(extent),
            Passing::Constant | Passing::Mutable | Passing::Value => None,
        })
        .next()
    else {
        return Ok(None);
    };
    let integer = target.integers.iter().find(|integer| integer.name == *extent);
    let encoded_bytes = integer.ok_or(RenderError::Malformed)?.value;
    let encoded_bytes =
        u32::try_from(encoded_bytes).map_err(|_overflow| RenderError::SizeOverflow)?;
    let module = module_path(CALLS, operation)?;
    let source = source(operation);
    let arguments = if function.parameters.len() > 1 {
        let path = ItemPath { module: module.clone(), name: String::from("Arguments") };
        let parameters = operation.input_parameters().map_err(RenderError::Model)?;
        let members = member::parameters(model, parameters)?;
        let place = Place {
            path,
            source: format!("the arguments of the call `{source}`"),
            c_name: input.ty.clone(),
        };
        let index =
            layouts.declare(place, &input.fields, encoded_bytes.checked_sub(2), &members)?;
        Some(index)
    } else {
        None
    };
    Ok(Some(Call {
        module,
        source,
        pallet: naming::text(operation.name.namespace),
        c_function: input.function.clone(),
        indices: [indices.pallet, indices.call],
        arguments,
        encoded_bytes,
    }))
}
