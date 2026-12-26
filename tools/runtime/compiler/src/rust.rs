//! The Rust target: the three generated packages of one runtime, rendered from its admitted
//! model and its C target, so that every Rust layout and export mirrors its C declaration.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use metadata::decode::FixedSizeError;
use metadata::decode::open::Metadata;
use metadata::depth::DepthError;

use crate::admission::Admitted;
use crate::growth::GrowError;
use crate::header::Target;
use crate::header::function::Declaration;
use crate::model::ModelError;
use crate::names::{NameError, RustNameError};
use crate::rust::dynamic::Dynamic;
use crate::rust::layout::Layouts;
use crate::rust::naming::TypeNames;
use crate::rust::operation::Operations;
use crate::rust::runtime_input::RuntimeInput;
use crate::rust::sequence::Sequence;
use crate::rust::storage::Key;
use crate::rust::storage::map::MapKey;

pub mod call;
pub mod constant;
pub mod decode;
pub mod dynamic;
pub mod export;
pub mod extension;
pub mod extrinsic;
pub mod import;
pub mod layout;
pub mod literal;
pub mod member;
pub mod naming;
pub mod operation;
pub mod package;
pub mod registry;
pub mod runtime_input;
pub mod sequence;
pub mod source;
pub mod storage;
pub mod structure;

/// The most items, modules, pieces or files one collection of the Rust target holds.
pub const MAX_ITEMS: usize = 1 << 16;

/// Reasons the Rust target of a runtime is not rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// A collection of the target did not grow; the inner error says why.
    Growth(GrowError),
    /// An item cannot be told apart from another name of its file through its modules.
    ImportCollision,
    /// A derived module or field name is a Rust keyword or a module name NAME-9 bans.
    Keyword {
        /// The name.
        name: String,
    },
    /// The model and its C target disagree, or hold a definition this target has no form for.
    Malformed,
    /// A question about the model has no answer; the inner error says why.
    Model(ModelError),
    /// Two types take one module, or a type's module is also a scale-info module.
    ModuleCollision {
        /// The module, its segments joined with `::`.
        module: String,
    },
    /// A name is not derived; the inner error says why.
    Name(NameError),
    /// A value nests deeper than the metadata allows types to.
    NestingTooDeep,
    /// The depth facts of a registry type cannot be determined.
    Registry(FixedSizeError),
    /// The Rust names of two types collide; the inner error names them.
    RustName(RustNameError),
    /// The fields of a layout encode to another size than its type.
    SizeMismatch {
        /// What the layout lays out.
        source: String,
    },
    /// A size does not fit its integer.
    SizeOverflow,
    /// One or more C exports declared by the header were not lowered to Rust.
    UnloweredExports {
        /// Number of unlowered header exports.
        count: usize,
        /// The first unlowered C export symbol.
        first: String,
    },
    /// A reserved variant and another variant of the same enum take the same native name.
    VariantNameCollision {
        /// The scale-info path and name of the reserved variant.
        name: String,
    },
}

/// One file of a generated package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// The path below the output directory, its segments separated by `/`.
    pub path: String,
    /// The text.
    pub text: String,
}

/// The Rust target of one runtime: its layouts and the operations it renders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    /// The fixed layouts.
    pub layouts: Layouts,
    /// The operations.
    pub operations: Operations,
    /// The inputs of dynamic size.
    pub dynamic: Dynamic,
    /// The cursors of sequences with admitted items.
    pub sequences: Vec<Sequence>,
    /// The storage keys with no inputs.
    pub keys: Vec<Key>,
    /// The storage maps whose key components have fixed encodings.
    pub map_keys: Vec<MapKey>,
    /// The results decoded as unit, a scalar or a padding-free fixed layout.
    pub fixed_outputs: Vec<decode::value::Output>,
    /// The decoded sequence views and their shared registry.
    pub sequence_outputs: Option<sequence::output::Outputs>,
    /// The empty and fixed-width inputs of runtime APIs.
    pub runtime_inputs: Vec<RuntimeInput>,
    /// The transaction extensions with no caller inputs.
    pub extensions: Vec<extension::EmptyExtension>,
    /// The generated extrinsic cursor.
    pub extrinsic: extrinsic::Extrinsic,
    /// The outputs with fieldless variants.
    pub fieldless_outputs: Vec<decode::variant::FieldlessOutput>,
    /// The pallet events with admitted payloads.
    pub events: Vec<decode::variant::event::Event>,
    /// Whole results using the nested event projections.
    pub nested_results: Vec<decode::variant::event::result::ResultOutput>,
    /// The cursors of the runtime's outer event record.
    pub event_cursors: Option<decode::variant::event::outer::Cursors>,
    /// The decoded records of compact fields.
    pub compact_records: decode::record::Records,
    /// The decoded records that borrow the input.
    pub borrowed_records: decode::borrowed::Records,
    /// The decoded owned records.
    pub owned_records: decode::owned::Records,
    /// The shared static metadata registry for wire validation.
    pub wire_registry: registry::Registry,
    /// Results sharing the decoder of a sequence item.
    pub sequence_records: Vec<sequence::record::Output>,
}

impl Interface {
    /// Verifies that every C export declared by `target` has a lowered Rust export.
    fn verify_exports(
        mut self,
        target: &Target<'_>,
        lowered: &BTreeSet<String>,
    ) -> Result<Self, RenderError> {
        let mut missing_count: usize = 0;
        let mut first_missing = None;
        for declaration in &target.declarations {
            if let Declaration::Function(function) = declaration
                && !lowered.contains(&function.name)
            {
                missing_count = missing_count.saturating_add(1);
                if first_missing.is_none() {
                    first_missing = Some(function.name.clone());
                }
            }
        }
        self.operations.pending = missing_count;
        if let Some(first) = first_missing {
            return Err(RenderError::UnloweredExports { count: missing_count, first });
        }
        Ok(self)
    }
}

/// The input-side lowering results shared across the decoder lowering passes.
struct LoweredInputs {
    layouts: Layouts,
    operations: Operations,
    runtime_inputs: Vec<RuntimeInput>,
    extensions: Vec<extension::EmptyExtension>,
    dynamic: Dynamic,
    extrinsic: extrinsic::Extrinsic,
}

/// Lowers layouts, calls, runtime inputs, extensions, dynamic composites, and extrinsics.
fn lower_inputs<'metadata>(
    model: &crate::model::Model<'metadata>,
    target: &Target<'metadata>,
    names: &TypeNames,
    lowered: &mut BTreeSet<String>,
) -> Result<LoweredInputs, RenderError> {
    let mut layouts = layout::lower(target, names, model)?;
    let operations = operation::lower(model, target, &mut layouts)?;
    let runtime_inputs = runtime_input::lower(model, target, &mut layouts)?;
    let extensions = extension::lower(model, target)?;
    let rendered = operations
        .calls
        .iter()
        .map(|call| call.c_function.clone())
        .chain(runtime_inputs.iter().map(|input| String::from(input.c_function())))
        .collect();
    let dynamic =
        dynamic::lowering::operations::lower(model, target, &mut layouts, names, &rendered)?;
    let extrinsic = extrinsic::lower(model, target, &layouts, &dynamic)?;
    lowered.extend(operations.constants.iter().map(|constant| constant.c_function.clone()));
    lowered.extend(operations.calls.iter().map(|call| call.c_function.clone()));
    lowered.extend(runtime_inputs.iter().map(|input| String::from(input.c_function())));
    lowered.extend(extensions.iter().map(|ext| String::from(ext.function())));
    lowered.extend(dynamic.operations.iter().map(|op| op.c_function.clone()));
    let _: bool = lowered.insert(target.extrinsic.cursor_function.clone());
    let _: bool = lowered.insert(target.extrinsic.cursor_next_function.clone());
    lowered.extend(target.extrinsic.encode_functions.iter().cloned());
    if let Some(raw_functions) = &target.extrinsic.raw_address_encode_functions {
        lowered.extend(raw_functions.iter().cloned());
    }
    lowered.extend(target.extrinsic.sign_functions.iter().cloned());
    Ok(LoweredInputs { layouts, operations, runtime_inputs, extensions, dynamic, extrinsic })
}

/// Lowers the non-event decoders and storage keys before event and result projection.
struct LoweredOutputs {
    fieldless_outputs: Vec<decode::variant::FieldlessOutput>,
    sequence_outputs: Option<sequence::output::Outputs>,
    sequences: Vec<Sequence>,
    keys: Vec<Key>,
    map_keys: Vec<MapKey>,
    fixed_outputs: Vec<decode::value::Output>,
    compact: decode::record::Records,
    owned: decode::owned::Records,
    borrowed_records: decode::borrowed::Records,
}

/// Lowers fieldless outputs, sequence outputs, storage keys, fixed decoders, and record decoders.
fn lower_outputs<'metadata>(
    model: &crate::model::Model<'metadata>,
    target: &Target<'metadata>,
    names: &TypeNames,
    layouts: &mut Layouts,
    dynamic: &Dynamic,
    lowered: &mut BTreeSet<String>,
) -> Result<LoweredOutputs, RenderError> {
    let fieldless_outputs = decode::variant::lower(model, target, names)?;
    lowered.extend(fieldless_outputs.iter().map(|output| String::from(output.function())));
    let sequence_outputs = sequence::output::lower(model, target)?;
    if let Some(outputs) = &sequence_outputs {
        lowered.extend(outputs.functions().map(String::from));
    }
    let sequences = sequence::lower(model, target, layouts, sequence_outputs.as_ref())?;
    lowered.extend(sequences.iter().map(|sequence| sequence.function.clone()));
    let keys = storage::lower(model, target)?;
    lowered.extend(keys.iter().map(|key| String::from(key.function())));
    let map_keys = storage::map::lower(model, target, layouts)?;
    lowered.extend(map_keys.iter().map(|key| String::from(key.function())));
    let fixed_outputs = decode::value::lower(model, target, layouts)?;
    lowered.extend(fixed_outputs.iter().map(|output| String::from(output.function())));
    let compact = decode::record::lower(model, target, layouts, names)?;
    lowered.extend(compact.functions().map(String::from));
    let owned = decode::owned::lower(model, target, layouts, names, &compact, dynamic, lowered)?;
    lowered.extend(owned.functions().map(String::from));
    let borrowed_records =
        decode::borrowed::lower(model, target, names, &sequences, dynamic, lowered)?;
    lowered.extend(borrowed_records.functions().map(String::from));
    Ok(LoweredOutputs {
        fieldless_outputs,
        sequence_outputs,
        sequences,
        keys,
        map_keys,
        fixed_outputs,
        compact,
        owned,
        borrowed_records,
    })
}

/// Returns the Rust target of the admitted `model`, whose C target is `target`.
pub fn lower<'metadata>(
    model: Admitted<'_, 'metadata>,
    target: &Target<'metadata>,
    metadata: &Metadata<'metadata>,
) -> Result<Interface, RenderError> {
    let model = model.model();
    let names = TypeNames::derive(model)?;
    let mut lowered = BTreeSet::new();
    let LoweredInputs { mut layouts, operations, runtime_inputs, extensions, dynamic, extrinsic } =
        lower_inputs(model, target, &names, &mut lowered)?;
    let LoweredOutputs {
        fieldless_outputs,
        sequence_outputs,
        mut sequences,
        keys,
        map_keys,
        fixed_outputs,
        compact,
        owned,
        borrowed_records,
    } = lower_outputs(model, target, &names, &mut layouts, &dynamic, &mut lowered)?;
    let views_by_name = index_views(&target.view_types);
    let context = decode::variant::event::Lower {
        model,
        views: &target.view_types,
        views_by_name: &views_by_name,
        layouts: &layouts,
        names: &names,
        inputs: &dynamic.composites,
        sequences: &[],
        type_prefix: &target.runtime_name.type_prefix,
        compact: &compact,
        borrowed: &borrowed_records,
        sequence_outputs: sequence_outputs.as_ref(),
    };
    let event_layouts = context.with_sequences(&sequences);
    let events = decode::variant::event::lower(&event_layouts, target)?;
    lowered.extend(events.iter().map(|event| String::from(event.function())));
    let event_cursors =
        decode::variant::event::outer::lower(&event_layouts, metadata, target, &events, &owned)?;
    if let Some(cursors) = &event_cursors {
        lowered.extend(cursors.functions().map(String::from));
    }
    let records =
        sequence::record::append(target, &context, &dynamic, &owned, &mut sequences, &mut lowered)?;
    let nested_results = decode::variant::event::result::lower(
        &context.with_sequences(&sequences),
        target,
        &mut lowered,
    )?;
    let wire_registry =
        render_wire_registry(model, metadata, &extrinsic, sequence_outputs.as_ref())?;
    let interface = Interface {
        layouts,
        operations,
        dynamic,
        sequences,
        keys,
        map_keys,
        fixed_outputs,
        sequence_outputs,
        runtime_inputs,
        extensions,
        extrinsic,
        fieldless_outputs,
        events,
        nested_results,
        event_cursors,
        compact_records: compact,
        borrowed_records,
        owned_records: owned,
        wire_registry,
        sequence_records: records,
    };
    interface.verify_exports(target, &lowered)
}

/// Indexes view declarations by C typedef name.
fn index_views(
    views: &[crate::header::layout::Struct],
) -> BTreeMap<&str, &crate::header::layout::Struct> {
    views.iter().map(|view| (view.name.as_str(), view)).collect()
}

/// Collects reachable wire type ids and renders the shared static registry.
fn render_wire_registry(
    model: &crate::model::Model<'_>,
    metadata: &Metadata<'_>,
    extrinsic: &extrinsic::Extrinsic,
    sequence_outputs: Option<&sequence::output::Outputs>,
) -> Result<registry::Registry, RenderError> {
    let mut ids = extrinsic.registry_ids().clone();
    if let Some(outputs) = sequence_outputs {
        ids.extend(outputs.registry_ids().iter().copied());
    }
    registry::render(model, metadata, &ids)
}

/// Returns the files of the three packages of `interface`, whose C target is `target`.
pub fn render(interface: &Interface, target: &Target<'_>) -> Result<Vec<File>, RenderError> {
    package::files(interface, target)
}

/// Maps a value nested past the metadata's limit to its error.
const fn too_deep(_: DepthError) -> RenderError {
    RenderError::NestingTooDeep
}
