//! Dynamic operation admission and placement from the metadata and C target.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use crate::growth;
use crate::header::Target;
use crate::header::function::{Declaration, Function, Passing};
use crate::model::Model;
use crate::model::operation::{Operation, OperationDefinition};
use crate::rust::dynamic::lowering::Lowering;
use crate::rust::dynamic::{self, Dynamic, InputKind, InputOperation, InputRoot};
use crate::rust::layout::Layouts;
use crate::rust::naming::{self, TypeNames};
use crate::rust::{self, RenderError, extension, operation, runtime_input, storage};

/// The largest local encoding buffer, as required by `PlainStyle` MEM-10.
const MAX_EXTENSION_PART_BYTES: u32 = 16_384;

/// The stem of the C names of one operation, without the runtime prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stem {
    /// The base.
    pub base: String,
    /// The module of the operation.
    pub module: Vec<String>,
    /// The upstream name of the operation.
    pub source: String,
}

const _: () = assert!(size_of::<Stem>() == 72, "a stem, a module and an operation name");

/// Lowers the operations of `model` whose inputs this renderer supports and whose C exports
/// are not in `rendered`.
pub(crate) fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
    type_names: &TypeNames,
    rendered: &BTreeSet<String>,
) -> Result<Dynamic, RenderError> {
    let mut functions: BTreeMap<&str, &Function> = BTreeMap::new();
    for declaration in &target.declarations {
        if let Declaration::Function(function) = declaration {
            let _: Option<&Function> = functions.insert(function.name.as_str(), function);
        }
    }
    let mut lowering = Lowering {
        model,
        layouts,
        names: type_names,
        declarations: target.dynamic_types.iter().map(|ty| (ty.name.as_str(), ty)).collect(),
        type_prefix: &target.runtime_name.type_prefix,
        bases: bases(model, target)?,
        placed: BTreeMap::new(),
        lowered: BTreeMap::new(),
        extension: false,
        composites: Vec::new(),
    };
    let mut operations = Vec::new();
    // reason: the C target holds the names of each operation of the model, in order.
    for (index, (operation, names)) in model.operations.iter().zip(&target.operations).enumerate() {
        let Some(kind) = input_kind(model, operation)? else { continue };
        let Some(input) = names.input.as_ref() else { continue };
        if rendered.contains(&input.function) {
            continue;
        }
        let function = functions.get(input.function.as_str()).ok_or(RenderError::Malformed)?;
        if !encodes_into_slice(function, &kind) {
            continue;
        }
        let module = operation_module(operation, &kind)?;
        let source = operation_source(operation, &kind);
        lowering.extension = matches!(kind, InputKind::Extension(_));
        let start = lowering.composites.len();
        let layouts_start = lowering.layouts.len();
        let root = if let Some(root) = lowering.input(operation, names, &module, &source, &kind)? {
            InputRoot::Composite(root)
        } else {
            lowering.composites.truncate(start);
            lowering.layouts.truncate(layouts_start);
            lowering.lowered.retain(|_, lowered| lowered.is_none_or(|composite| composite < start));
            match kind {
                InputKind::Call(_) => InputRoot::CheckedCall(index),
                InputKind::RuntimeApi | InputKind::ViewFunction(_) => {
                    InputRoot::CheckedInput(index)
                }
                InputKind::Extension(_) | InputKind::Storage { prefix: _, hasher: _ } => continue,
            }
        };
        let operation = InputOperation {
            module,
            source,
            namespace: naming::text(operation.name.namespace),
            c_function: input.function.clone(),
            kind,
            root,
        };
        growth::push(&mut operations, operation, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(Dynamic { placed: lowering.placed, composites: lowering.composites, operations })
}

/// Returns the kind and prefix of an operation this lowering handles.
fn input_kind(
    model: &Model<'_>,
    operation: &Operation<'_>,
) -> Result<Option<InputKind>, RenderError> {
    Ok(match &operation.definition {
        OperationDefinition::Call { indices, parameters: _ } => {
            Some(InputKind::Call([indices.pallet, indices.call]))
        }
        OperationDefinition::RuntimeApi { parameters: _, output: _ } => Some(InputKind::RuntimeApi),
        OperationDefinition::ViewFunction { parameters: _, output: _, query_id } => {
            let query_id = <[u8; dynamic::QUERY_ID_BYTES]>::try_from(*query_id)
                .map_err(|_failure| RenderError::Malformed)?;
            Some(InputKind::ViewFunction(query_id))
        }
        OperationDefinition::Extension { parameters, implicit_version: None } => {
            let [value, implicit] = parameters.as_slice() else {
                return Err(RenderError::Malformed);
            };
            let value = model.type_by_id(value.ty).ok_or(RenderError::Malformed)?;
            let implicit = model.type_by_id(implicit.ty).ok_or(RenderError::Malformed)?;
            match (value.max_size, implicit.max_size) {
                (Some(0), Some(0)) => None,
                (Some(value), Some(implicit))
                    if value <= MAX_EXTENSION_PART_BYTES
                        && implicit <= MAX_EXTENSION_PART_BYTES =>
                {
                    Some(InputKind::Extension([value, implicit]))
                }
                (Some(_), Some(_)) | (None, _) | (_, None) => None,
            }
        }
        OperationDefinition::Storage { parameters, output: _, prefix, hashers } => {
            let ([parameter], [hasher]) = (parameters.as_slice(), hashers.as_slice()) else {
                return Ok(None);
            };
            let ty = model.require(parameter.ty).map_err(RenderError::Model)?;
            if hasher.carries_key() && ty.fixed_size.is_none() {
                Some(InputKind::Storage { prefix: *prefix, hasher: *hasher })
            } else {
                None
            }
        }
        OperationDefinition::Constant { output: _, value: _ }
        | OperationDefinition::CustomValue { output: _, value: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::Extension { parameters: _, implicit_version: Some(_) }
        | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
        | OperationDefinition::PalletError { output: _ } => None,
    })
}

/// Returns whether `function` takes its input, then the output bytes and the length it writes.
fn encodes_into_slice(function: &Function, kind: &InputKind) -> bool {
    let types: Vec<(&str, &Passing)> = function
        .parameters
        .iter()
        .map(|parameter| (parameter.type_name.as_str(), &parameter.passing))
        .collect();
    let [(_, Passing::Constant), rest @ ..] = types.as_slice() else { return false };
    let bytes = ("BittensorMetalMutSlice", &Passing::Value);
    let length = ("size_t", &Passing::Mutable);
    match kind {
        InputKind::Extension(_) => rest == [bytes, length, bytes, length],
        InputKind::Call(_)
        | InputKind::RuntimeApi
        | InputKind::ViewFunction(_)
        | InputKind::Storage { prefix: _, hasher: _ } => rest == [bytes, length],
    }
}

/// Returns the upstream name of `operation`.
fn operation_source(operation: &Operation<'_>, kind: &InputKind) -> String {
    if matches!(kind, InputKind::Extension(_)) {
        return naming::text(operation.name.operation);
    }
    format!(
        "{}::{}",
        naming::text(operation.name.namespace),
        naming::text(operation.name.operation)
    )
}

/// Returns the module of `operation` within its namespace.
fn operation_module(
    operation: &Operation<'_>,
    kind: &InputKind,
) -> Result<Vec<String>, RenderError> {
    let family = match kind {
        InputKind::Call(_) => return operation::module_path(operation::CALLS, operation),
        InputKind::Extension(_) => return extension::module_path(operation),
        InputKind::RuntimeApi => return runtime_input::module_path(operation),
        InputKind::ViewFunction(_) => operation::VIEW_FUNCTIONS,
        InputKind::Storage { prefix: _, hasher: _ } => storage::STORAGE,
    };
    Ok(vec![
        String::from(family),
        naming::module_name(operation.name.namespace)?,
        naming::module_name(operation.name.operation)?,
    ])
}

/// Returns the C name bases of the operations, with their modules, longest first.
fn bases(model: &Model<'_>, target: &Target<'_>) -> Result<Vec<Stem>, RenderError> {
    let mut writer = Vec::new();
    // reason: the C target holds the names of each operation of the model, in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let Some(kind) = input_kind(model, operation)? else { continue };
        let Some(input) = names.input.as_ref() else { continue };
        let Some(base) = input
            .ty
            .strip_prefix(&target.runtime_name.type_prefix)
            .and_then(|ty| ty.strip_suffix(kind.type_name()))
        else {
            continue;
        };
        let entry = Stem {
            base: String::from(base),
            module: operation_module(operation, &kind)?,
            source: operation_source(operation, &kind),
        };
        growth::push(&mut writer, entry, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    writer.sort_unstable_by(|left, right| {
        right.base.len().cmp(&left.base.len()).then_with(|| left.base.cmp(&right.base))
    });
    Ok(writer)
}
