//! Unified C header lowering: converts a [`Model`] into a [`Target`] and its internal [`Catalog`]
//! in a single coherent pass with zero duplicate pipelines.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::growth;
use crate::header::builtins::Builtin;
use crate::header::function::Declaration;
use crate::header::layout::{Alias, Field, FieldType, PointerTarget, Scalar, Struct};
use crate::header::naming::{NameTable, Role, SpelledOperation};
use crate::header::{self, LowerError, OperationNames, Target};
use crate::model::Model;
use crate::model::operation::{CallIndex, ImplicitVersion, OperationDefinition};
use crate::names::RuntimeName;

mod operations;
mod records;

/// One lowered C field corresponding to an operation parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParamField {
    /// C field identifier.
    pub name: String,
    /// Original scale-info parameter type id.
    pub ty: TypeId,
}

/// Lowered C representation of a scale-info type in a specific [`Role`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Carrier {
    /// Zero-sized type (carries no bytes).
    Unit,
    /// Direct C scalar (`BtBool`, `uint8_t`, ..., `int64_t`).
    Scalar(Scalar),
    /// Direct `BtSlice` (`str`, `Vec<u8>`, `BoundedVec<u8, _>`).
    Slice,
    /// Direct base `include/bittensor.h` type (`BtAccountId32`, `BtH256`, `BtRuntimeOptionalEra`, ...).
    Builtin(Builtin),
    /// Direct wide integer from `include/bittensor.h` (`BtU128`, `BtI128`, `BtU256`, `BtI256`).
    Wide(Primitive),
    /// Inline fixed-size array `[elem; len]`.
    Array {
        /// Element carrier.
        elem: Box<Self>,
        /// Fixed element count.
        len: u32,
    },
    /// Generated `typedef uint8_t Bt<Stem><Name>;` fieldless enum.
    UnitEnum(String),
    /// Generated `struct Bt<Stem><Name>`.
    Struct(String),
    /// Pointer to a generated `struct Bt<Stem><Name>` (`const T *`).
    Pointer(String),
}

impl Carrier {
    /// Returns the C type name when this carrier can be named directly (i.e. not `Unit` or an
    /// inline `Array`).
    pub(crate) fn c_type_name(&self) -> Option<&str> {
        match self {
            Self::Unit | Self::Array { elem: _, len: _ } => None,
            Self::Scalar(scalar) => Some(scalar.c_name()),
            Self::Slice => Some("BtSlice"),
            Self::Builtin(builtin) => Some(builtin.c_name()),
            Self::Wide(primitive) => header::builtins::wide_c_name(*primitive),
            Self::UnitEnum(name) | Self::Struct(name) | Self::Pointer(name) => Some(name.as_str()),
        }
    }

    /// Converts this carrier into a struct [`FieldType`] and optional array extent.
    pub(crate) fn to_field_type(&self) -> Result<(FieldType, Option<u32>), LowerError> {
        match self {
            Self::Unit => Err(LowerError::Malformed),
            Self::Scalar(scalar) => Ok((FieldType::Scalar(*scalar), None)),
            Self::Slice => Ok((FieldType::Slice, None)),
            Self::Builtin(builtin) => Ok((FieldType::Named(String::from(builtin.c_name())), None)),
            Self::Wide(primitive) => {
                let name =
                    header::builtins::wide_c_name(*primitive).ok_or(LowerError::Malformed)?;
                Ok((FieldType::Named(String::from(name)), None))
            }
            Self::UnitEnum(name) | Self::Struct(name) => Ok((FieldType::Named(name.clone()), None)),
            Self::Pointer(name) => Ok((
                FieldType::Pointer { target: PointerTarget::Named(name.clone()), many: false },
                None,
            )),
            Self::Array { elem, len } => {
                let (inner_ty, inner_len) = elem.to_field_type()?;
                let total = match inner_len {
                    Some(previous) => previous.checked_mul(*len).ok_or(LowerError::SizeOverflow)?,
                    None => *len,
                };
                Ok((inner_ty, Some(total)))
            }
        }
    }
}

/// One wire element codec handled by a deduplicated sequence cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CursorCodec {
    /// Unique non-zero 32-bit tag stored in `SeqCursorState.tag`.
    pub tag: u32,
    /// Original scale-info element `TypeId` (before unwrapping `Compact`).
    pub elem_ty: TypeId,
}

/// Lowered metadata for one deduplicated sequence cursor (`Bt<Stem><Elem>Cursor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CursorPlan {
    /// C cursor struct name.
    pub cursor_name: String,
    /// C `cursor_next` function name.
    pub next_function: String,
    /// C item type name yielded by `cursor_next`, or `None` for zero-sized items.
    pub item_c_type: Option<String>,
    /// Wire element `TypeId`s dispatched by this cursor's `next` function.
    pub codecs: Vec<CursorCodec>,
}

/// How a storage key encoder receives its caller-supplied key parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StorageKeyPassing {
    /// Storage value with no key parameters.
    Empty,
    /// Single non-array key parameter passed directly as `const <c_type> *key`.
    Direct {
        /// Key parameter scale-info type id.
        ty: TypeId,
        /// C type name of the key parameter.
        c_type: String,
    },
    /// Multi-part or fixed-array key passed as `const <name> *key`.
    Struct {
        /// Generated key struct name.
        name: String,
        /// Key fields in metadata order.
        fields: Vec<ParamField>,
    },
}

/// How a transaction extension receives its caller inputs (both standalone and in
/// `TransactionExtensions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExtensionInputMode {
    /// Extension takes no caller input fields.
    Empty,
    /// Single unwrapped explicit field (e.g. `CheckNonce` -> `uint32_t`).
    DirectExplicit {
        /// Unwrapped explicit scale-info type id.
        ty: TypeId,
        /// C type name.
        c_type: String,
        /// Scale-info edges crossed when unwrapping extension wrappers.
        edges: u8,
    },
    /// Single implicit field (e.g. `CheckGenesis` -> `BtH256`).
    DirectImplicit {
        /// Implicit scale-info type id.
        ty: TypeId,
        /// C type name.
        c_type: String,
    },
    /// Both explicit and implicit fields carried in one flat struct.
    Pair {
        /// Generated input struct name.
        struct_name: String,
        /// C field name for the unwrapped explicit value.
        explicit_field: String,
        /// Unwrapped explicit scale-info type id.
        explicit_ty: TypeId,
        /// Scale-info edges crossed when unwrapping extension wrappers.
        explicit_edges: u8,
        /// C field name for the implicit value.
        implicit_field: String,
        /// Implicit scale-info type id.
        implicit_ty: TypeId,
    },
}

/// Lowered metadata for one operation, consumed directly by `c_emit`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OperationPlan {
    /// Pallet call encoder.
    Call {
        /// Pallet and call wire indices.
        indices: CallIndex,
        /// C export function name.
        encode_fn: String,
        /// Standalone args struct name when `args_fields` is non-empty.
        args_struct: Option<String>,
        /// Data-carrying parameter fields in metadata order.
        args_fields: Vec<ParamField>,
        /// Exact encoded length when fixed-size.
        fixed_size: Option<usize>,
    },
    /// Storage entry key encoder and value decoder.
    Storage {
        /// 32-byte `Twox128(pallet) || Twox128(entry)` prefix.
        prefix: [u8; crate::model::STORAGE_PREFIX_BYTES],
        /// Per-key hashers in metadata order.
        hashers: Vec<StorageHasher>,
        /// Original key parameter type ids (including zero-sized ones, matching `hashers`).
        key_params: Vec<TypeId>,
        /// How caller key inputs are passed.
        key_passing: StorageKeyPassing,
        /// Key encoder export name.
        encode_fn: String,
        /// Value decoder export name.
        decode_fn: String,
        /// Stored value scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
    },
    /// Embedded pallet constant decoder.
    Constant {
        /// Decoder export name.
        decode_fn: String,
        /// Constant scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
        /// Index of this operation in `model.operations`.
        operation_index: usize,
    },
    /// Embedded metadata custom value decoder.
    CustomValue {
        /// Decoder export name.
        decode_fn: String,
        /// Custom value scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
        /// Index of this operation in `model.operations`.
        operation_index: usize,
    },
    /// Pallet event enum decoder.
    Event {
        /// Decoder export name.
        decode_fn: String,
        /// Event scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
    },
    /// Pallet error enum decoder.
    PalletError {
        /// Decoder export name.
        decode_fn: String,
        /// Error scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
    },
    /// Runtime API method encoder and decoder.
    RuntimeApi {
        /// Input encoder export name.
        encode_fn: String,
        /// Input struct name when `input_fields` is non-empty.
        input_struct: Option<String>,
        /// Data-carrying parameter fields in metadata order.
        input_fields: Vec<ParamField>,
        /// Result decoder export name.
        decode_fn: String,
        /// Result scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
    },
    /// Pallet view function encoder (prepends `query_id`) and decoder.
    ViewFunction {
        /// Input encoder export name.
        encode_fn: String,
        /// Input struct name when `input_fields` is non-empty.
        input_struct: Option<String>,
        /// Data-carrying parameter fields in metadata order.
        input_fields: Vec<ParamField>,
        /// Result decoder export name.
        decode_fn: String,
        /// Result scale-info type id.
        output_ty: TypeId,
        /// C output type name, or `None` for zero-sized values.
        output_c_type: Option<String>,
        /// Index of this operation in `model.operations` (for `query_id`).
        operation_index: usize,
    },
    /// Transaction extension encoder.
    Extension {
        /// Extension encoder export name.
        encode_fn: String,
        /// Field name inside `TransactionExtensions`.
        ext_field_name: String,
        /// How caller inputs are passed.
        input_mode: ExtensionInputMode,
        /// Original metadata explicit type id.
        explicit_ty: TypeId,
        /// Original metadata implicit type id.
        implicit_ty: TypeId,
        /// Runtime-owned implicit version, when applicable.
        implicit_version: Option<ImplicitVersion>,
        /// Index of this operation in `model.operations`.
        operation_index: usize,
    },
    /// Runtime extrinsic family.
    Extrinsic {
        /// Index of this operation in `model.operations`.
        operation_index: usize,
    },
}

/// Complete lowered C catalog attached to [`Target`] for zero-recomputation code emission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    /// C carrier for each `(TypeId, Role)` lowered into the header.
    carriers: BTreeMap<(TypeId, Role), Carrier>,
    /// Generated C struct names referenced via pointers before their definition (require forward
    /// declarations).
    forward_declared: BTreeSet<String>,
    /// Canonical `TypeId`s held behind `const T *` pointers in `Role::Input` fields.
    pointer_targets: BTreeSet<TypeId>,
    /// Deduplicated sequence cursors in emission order.
    cursors: Vec<CursorPlan>,
    /// Lookup from `(seq_elem_ty, cursor_name)` -> unique 32-bit cursor tag.
    cursor_tags: BTreeMap<(TypeId, String), u32>,
    /// Multi-field call variants that directly reuse standalone call `Args` structs:
    /// `(canonical_pallet_call_id, call_index) -> args_struct_name`.
    call_variant_args: BTreeMap<(TypeId, u8), String>,
    /// C type name of the runtime's outer call.
    outer_call_c_type: String,
    /// Lowered operation plans in `model.operations` order.
    operations: Vec<OperationPlan>,
}

impl Catalog {
    /// Returns an empty catalog for constructing synthetic [`Target`] fixtures.
    pub const fn empty() -> Self {
        Self {
            carriers: BTreeMap::new(),
            forward_declared: BTreeSet::new(),
            pointer_targets: BTreeSet::new(),
            cursors: Vec::new(),
            cursor_tags: BTreeMap::new(),
            call_variant_args: BTreeMap::new(),
            outer_call_c_type: String::new(),
            operations: Vec::new(),
        }
    }

    /// Returns the lowered C carriers map.
    pub(crate) const fn carriers(&self) -> &BTreeMap<(TypeId, Role), Carrier> {
        &self.carriers
    }

    /// Returns the forward-declared struct names.
    pub(crate) const fn forward_declared(&self) -> &BTreeSet<String> {
        &self.forward_declared
    }

    /// Returns the canonical `TypeId`s broken to pointers in `Role::Input` fields.
    pub(crate) const fn pointer_targets(&self) -> &BTreeSet<TypeId> {
        &self.pointer_targets
    }

    /// Returns the deduplicated sequence cursors in emission order.
    pub(crate) fn cursors(&self) -> &[CursorPlan] {
        &self.cursors
    }

    /// Returns the `(elem_ty, cursor_name) -> tag` lookup map.
    pub(crate) const fn cursor_tags(&self) -> &BTreeMap<(TypeId, String), u32> {
        &self.cursor_tags
    }

    /// Returns the C type name of the runtime's outer call.
    pub(crate) fn outer_call_c_type(&self) -> &str {
        &self.outer_call_c_type
    }

    /// Returns the lowered operation plans in model order.
    pub(crate) fn operations(&self) -> &[OperationPlan] {
        &self.operations
    }
}

const _: () = assert!(size_of::<ParamField>() <= 40, "one parameter field name and type id");
const _: () = assert!(size_of::<CursorCodec>() <= 16, "one cursor codec tag and element type id");
const _: () = assert!(size_of::<CursorPlan>() <= 128, "one deduplicated cursor descriptor");
const _: () = assert!(size_of::<OperationPlan>() <= 256, "one lowered operation plan");

/// Mutable lowering state threaded through record and operation lowering.
pub(crate) struct Lowerer<'lowering, 'metadata> {
    /// Derived runtime naming prefixes.
    pub runtime_name: &'lowering RuntimeName,
    /// Source model.
    pub model: &'lowering Model<'metadata>,
    /// Precomputed collision-driven type name table.
    pub names: &'lowering NameTable,
    /// Precomputed operation names in `model.operations` order.
    pub spelled_ops: &'lowering [SpelledOperation],
    /// Generated unit-enum typedefs, keyed by C name for deduplication.
    pub aliases: BTreeMap<String, Alias>,
    /// Generated structs, keyed by C name for deduplication.
    pub structs: BTreeMap<String, Struct>,
    /// Insertion order of structs before topological sorting.
    pub struct_order: Vec<String>,
    /// Lowered carrier cache keyed by `(canonical_or_raw_id, Role)`.
    pub carriers: BTreeMap<(TypeId, Role), Carrier>,
    /// Active types currently being lowered (guards against cycles).
    pub in_progress: BTreeSet<(TypeId, Role)>,
    /// Deduplicated sequence cursors keyed by cursor C struct name.
    pub cursors_by_name: BTreeMap<String, usize>,
    /// Sequence cursors in emission order.
    pub cursors: Vec<CursorPlan>,
    /// Lookup from `(elem_ty, cursor_name)` -> unique 32-bit tag.
    pub cursor_tags: BTreeMap<(TypeId, String), u32>,
    /// Next 32-bit cursor tag to allocate.
    pub next_cursor_tag: u32,
    /// Canonical `TypeId`s broken to pointers (`const T *`) in `Role::Input` fields to eliminate
    /// by-value struct dependency cycles.
    pub pointer_targets: BTreeSet<TypeId>,
    /// Multi-field call variants mapped to their standalone `Args` struct name.
    pub call_variant_args: BTreeMap<(TypeId, u8), String>,
    /// Standalone call `Args` structs indexed by C name for pallet call union reuse.
    pub call_args_by_op: Vec<Option<String>>,
    /// Operation plans built during lowering.
    pub op_plans: Vec<OperationPlan>,
    /// Public `OperationNames` built during lowering.
    pub op_names: Vec<OperationNames>,
}

/// Lowers `model` into a [`Target`] using `runtime_name`.
pub(crate) fn run<'metadata>(
    model: &Model<'metadata>,
    runtime_name: RuntimeName,
) -> Result<Target<'metadata>, LowerError> {
    let names = NameTable::build(model, &runtime_name)?;
    let spelled_ops = header::naming::spell_operations(model, &runtime_name)?;
    let extrinsic = operations::extrinsic_names(model, &runtime_name);
    let mut lowerer = init_lowerer(&runtime_name, model, &names, &spelled_ops)?;
    register_call_variant_args(&mut lowerer)?;
    operations::lower_all(&mut lowerer, &extrinsic)?;
    let outer_call_carrier = lowerer.ensure_type(model.outer_call, Role::Input)?;
    let outer_call_c_type =
        String::from(outer_call_carrier.c_type_name().ok_or(LowerError::Malformed)?);
    let mut final_declarations = Vec::new();
    operations::append_functions(
        &lowerer,
        &extrinsic,
        &outer_call_c_type,
        &mut final_declarations,
    )?;
    let (sorted_structs, forward_declared) =
        topo_sort_structs(&lowerer.structs, &lowerer.struct_order)?;
    let aliases: Vec<Alias> = lowerer.aliases.into_values().collect();
    let integers = operations::collect_integers(
        model,
        &runtime_name,
        &spelled_ops,
        &aliases,
        &sorted_structs,
    )?;
    let outer_call_type_index = model.type_index(model.outer_call).ok_or(LowerError::Malformed)?;
    let operations = lowerer.op_names;
    let catalog = Catalog {
        carriers: lowerer.carriers,
        forward_declared,
        pointer_targets: lowerer.pointer_targets,
        cursors: lowerer.cursors,
        cursor_tags: lowerer.cursor_tags,
        call_variant_args: lowerer.call_variant_args,
        outer_call_c_type,
        operations: lowerer.op_plans,
    };
    Ok(Target {
        runtime_name,
        identity: model.identity,
        extrinsic,
        outer_call_type_index,
        operations,
        integers,
        aliases,
        fixed_types: Vec::new(),
        dynamic_types: sorted_structs,
        view_types: Vec::new(),
        declarations: final_declarations,
        catalog,
    })
}

/// Initializes an empty [`Lowerer`] with precomputed cycle-breaking pointer targets.
fn init_lowerer<'lowering, 'metadata>(
    runtime_name: &'lowering RuntimeName,
    model: &'lowering Model<'metadata>,
    names: &'lowering NameTable,
    spelled_ops: &'lowering [SpelledOperation],
) -> Result<Lowerer<'lowering, 'metadata>, LowerError> {
    Ok(Lowerer {
        runtime_name,
        model,
        names,
        spelled_ops,
        aliases: BTreeMap::new(),
        structs: BTreeMap::new(),
        struct_order: Vec::new(),
        carriers: BTreeMap::new(),
        in_progress: BTreeSet::new(),
        cursors_by_name: BTreeMap::new(),
        cursors: Vec::new(),
        cursor_tags: BTreeMap::new(),
        next_cursor_tag: 0x4353_0001,
        pointer_targets: compute_pointer_targets(model)?,
        call_variant_args: BTreeMap::new(),
        call_args_by_op: vec![None; model.operations.len()],
        op_plans: Vec::new(),
        op_names: Vec::new(),
    })
}

/// Pre-registers `(canonical_pallet_call_id, call_index) -> ArgsStructName` for every call
/// operation with at least two data-carrying parameters, so pallet `Call` enums reuse the
/// standalone `Args` structs directly.
fn register_call_variant_args(lowerer: &mut Lowerer<'_, '_>) -> Result<(), LowerError> {
    let pallet_map = pallet_call_map(lowerer.model)?;
    // reason: `spelled_ops` and `call_args_by_op` have one entry per operation.
    for (index, (operation, spelled)) in
        lowerer.model.operations.iter().zip(lowerer.spelled_ops).enumerate()
    {
        let OperationDefinition::Call { indices, parameters } = &operation.definition else {
            continue;
        };
        let mut carried: usize = 0;
        for param in parameters {
            if lowerer.model.type_carries_data(param.ty).map_err(|_err| LowerError::Malformed)? {
                carried = carried.saturating_add(1);
            }
        }
        if carried == 0 {
            continue;
        }
        let args_name = spelled.input_struct.clone().ok_or(LowerError::Malformed)?;
        *lowerer.call_args_by_op.get_mut(index).ok_or(LowerError::Malformed)? =
            Some(args_name.clone());
        if carried >= 2
            && let Some(&pallet_call_id) = pallet_map.get(&indices.pallet)
        {
            let _: Option<String> =
                lowerer.call_variant_args.insert((pallet_call_id, indices.call), args_name);
        }
    }
    Ok(())
}

/// Inserts a struct declaration into `lowerer.structs` if not already present, or verifies
/// duplicate names agree on fields.
pub(crate) fn insert_struct(
    lowerer: &mut Lowerer<'_, '_>,
    declaration: Struct,
) -> Result<(), LowerError> {
    if let Some(existing) = lowerer.structs.get(&declaration.name) {
        if existing.fields == declaration.fields {
            return Ok(());
        }
        if let (Some(first), Some(second)) = (existing.type_id, declaration.type_id)
            && first != second
        {
            return Err(LowerError::DuplicateType { first, second });
        }
        return Err(LowerError::DuplicateName);
    }
    growth::push(&mut lowerer.struct_order, declaration.name.clone(), header::MAX_DECLARATIONS)
        .map_err(LowerError::Growth)?;
    let _: Option<Struct> = lowerer.structs.insert(declaration.name.clone(), declaration);
    Ok(())
}

/// Inserts a unit-enum typedef alias into `lowerer.aliases` if not already present.
pub(crate) fn insert_alias(lowerer: &mut Lowerer<'_, '_>, alias: Alias) -> Result<(), LowerError> {
    if let Some(existing) = lowerer.aliases.get(&alias.name) {
        if existing.target == alias.target {
            return Ok(());
        }
        return Err(LowerError::DuplicateName);
    }
    let _: Option<Alias> = lowerer.aliases.insert(alias.name.clone(), alias);
    Ok(())
}

/// Maps pallet index -> canonical `TypeId` of each pallet's `Call` enum from `model.outer_call`.
fn pallet_call_map(model: &Model<'_>) -> Result<BTreeMap<u8, TypeId>, LowerError> {
    let mut map = BTreeMap::new();
    let Some(outer) = model.type_by_id(model.outer_call) else { return Ok(map) };
    let TypeDef::Variant(pallets) = outer.source.type_def else { return Ok(map) };
    for pallet in &pallets {
        let pallet = pallet.map_err(|_err| LowerError::Malformed)?;
        let mut fields = pallet.fields.iter();
        let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { continue };
        let canonical = model.canonical_id(field.ty);
        let _: Option<TypeId> = map.insert(pallet.index, canonical);
    }
    Ok(map)
}

/// DFS visitation mark for topological sorting of struct value-dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisitMark {
    /// Not yet visited.
    Unseen,
    /// Currently on the active recursion stack.
    Visiting,
    /// Emitted into the sorted output.
    Done,
}

/// Topologically orders structs so every by-value dependency is defined before its enclosing
/// struct, and records every struct referenced via a pointer before its definition.
fn topo_sort_structs(
    structs: &BTreeMap<String, Struct>,
    order: &[String],
) -> Result<(Vec<Struct>, BTreeSet<String>), LowerError> {
    let mut marks: BTreeMap<&str, VisitMark> = BTreeMap::new();
    let mut sorted = Vec::with_capacity(order.len());
    let mut position: BTreeMap<String, usize> = BTreeMap::new();
    let mut pointer_refs: Vec<(String, String)> = Vec::new();
    for name in order {
        visit_struct(name, structs, &mut marks, &mut sorted, &mut position, &mut pointer_refs)?;
    }
    let mut forward_declared = BTreeSet::new();
    for (owner, target) in pointer_refs {
        let owner_pos = position.get(&owner).copied().unwrap_or(usize::MAX);
        let target_pos = position.get(&target).copied().unwrap_or(0);
        if target_pos >= owner_pos && structs.contains_key(&target) {
            let _: bool = forward_declared.insert(target);
        }
    }
    Ok((sorted, forward_declared))
}

/// Iterative DFS traversal for [`topo_sort_structs`].
fn visit_struct<'map>(
    start: &'map str,
    structs: &'map BTreeMap<String, Struct>,
    marks: &mut BTreeMap<&'map str, VisitMark>,
    sorted: &mut Vec<Struct>,
    position: &mut BTreeMap<String, usize>,
    pointer_refs: &mut Vec<(String, String)>,
) -> Result<(), LowerError> {
    if marks.get(start).copied().unwrap_or(VisitMark::Unseen) == VisitMark::Done {
        return Ok(());
    }
    let mut stack: Vec<(&'map str, Vec<&'map str>, usize)> = Vec::new();
    push_struct_frame(start, structs, marks, pointer_refs, &mut stack);
    // Bound: each struct enters `stack` once and each value dependency is inspected once.
    while let Some(frame) = stack.last_mut() {
        if let Some(&dep) = frame.1.get(frame.2) {
            frame.2 = frame.2.saturating_add(1);
            match marks.get(dep).copied().unwrap_or(VisitMark::Unseen) {
                VisitMark::Done => {}
                VisitMark::Visiting => return Err(LowerError::Malformed),
                VisitMark::Unseen => {
                    push_struct_frame(dep, structs, marks, pointer_refs, &mut stack);
                }
            }
            continue;
        }
        let (finished, _, _) = stack.pop().ok_or(LowerError::Malformed)?;
        if let Some(declaration) = structs.get(finished) {
            let slot = sorted.len();
            let _: Option<usize> = position.insert(declaration.name.clone(), slot);
            sorted.push(declaration.clone());
        }
        let _: Option<VisitMark> = marks.insert(finished, VisitMark::Done);
    }
    Ok(())
}

/// Marks `name` visiting, collects its direct struct dependencies, and pushes a DFS frame.
fn push_struct_frame<'map>(
    name: &'map str,
    structs: &'map BTreeMap<String, Struct>,
    marks: &mut BTreeMap<&'map str, VisitMark>,
    pointer_refs: &mut Vec<(String, String)>,
    stack: &mut Vec<(&'map str, Vec<&'map str>, usize)>,
) {
    let _: Option<VisitMark> = marks.insert(name, VisitMark::Visiting);
    let mut raw_deps = Vec::new();
    if let Some(declaration) = structs.get(name) {
        collect_field_deps(&declaration.fields, name, &mut raw_deps, pointer_refs);
    }
    let mut deps = Vec::with_capacity(raw_deps.len());
    for dep in raw_deps {
        if let Some((dep_key, _)) = structs.get_key_value(&dep) {
            deps.push(dep_key.as_str());
        }
    }
    stack.push((name, deps, 0));
}

/// Collects by-value struct dependencies and pointer references iteratively from `fields`.
fn collect_field_deps(
    fields: &[Field],
    owner: &str,
    value_deps: &mut Vec<String>,
    pointer_refs: &mut Vec<(String, String)>,
) {
    let mut pending = vec![fields];
    // Bound: every nested slice belongs to a finite struct field tree and is popped once.
    while let Some(slice) = pending.pop() {
        for field in slice {
            match &field.ty {
                FieldType::Named(dep) => value_deps.push(dep.clone()),
                FieldType::Pointer { target: PointerTarget::Named(dep), many: _ } => {
                    pointer_refs.push((String::from(owner), dep.clone()));
                }
                FieldType::Fields(nested) | FieldType::UnionFields(nested) => {
                    pending.push(nested.as_slice());
                }
                FieldType::AlignedStorage(_)
                | FieldType::Pointer {
                    target: PointerTarget::Scalar(_) | PointerTarget::Void,
                    many: _,
                }
                | FieldType::Scalar(_)
                | FieldType::Size
                | FieldType::Slice => {}
            }
        }
    }
}

/// Formats `path` segments joined by `.` for collision diagnostics.
pub(crate) fn rendered_path(path: &[&[u8]]) -> String {
    let mut output = String::new();
    for (index, segment) in path.iter().enumerate() {
        if index != 0 {
            output.push('.');
        }
        for &byte in *segment {
            output.push(char::from(byte));
        }
    }
    output
}

/// Formats upstream bytes as ASCII text.
pub(crate) fn ascii_text(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

/// Appends one `Declaration` within [`header::MAX_DECLARATIONS`].
pub(crate) fn push_decl(
    declarations: &mut Vec<Declaration>,
    declaration: Declaration,
) -> Result<(), LowerError> {
    growth::push(declarations, declaration, header::MAX_DECLARATIONS).map_err(LowerError::Growth)
}

/// Computes the deterministic minimal set of canonical `TypeId`s that must be held behind a C
/// pointer (`const T *`) in `Role::Input` fields so no by-value struct dependency cycle exists.
fn compute_pointer_targets(model: &Model<'_>) -> Result<BTreeSet<TypeId>, LowerError> {
    let mut targets = BTreeSet::new();
    let outer = model.canonical_id(model.outer_call);
    if model.type_by_id(outer).is_some_and(|ty| ty.recursive) {
        let _: bool = targets.insert(outer);
    }
    let edges = build_value_edges(model)?;
    // Bound: each iteration inserts one previously uninserted canonical `TypeId` from `edges`.
    while let Some(breaker) = find_cycle_breaker(&edges, &targets) {
        let _: bool = targets.insert(breaker);
    }
    Ok(targets)
}

/// Collects direct by-value child `TypeId` edges for all recursive non-sequence, non-`Option`
/// canonical types in `model`.
fn build_value_edges(model: &Model<'_>) -> Result<BTreeMap<TypeId, Vec<TypeId>>, LowerError> {
    let mut edges: BTreeMap<TypeId, Vec<TypeId>> = BTreeMap::new();
    for ty in &model.types {
        if !ty.recursive {
            continue;
        }
        let canonical = model.canonical_id(ty.source.type_id);
        let special = header::builtins::match_builtin(model, canonical).is_some()
            || header::builtins::match_option(model, canonical).is_some();
        let transparent = header::builtins::transparent_inner(model, canonical).is_some()
            || header::builtins::is_raw_byte_sequence(model, canonical)?;
        if canonical != ty.source.type_id || special || transparent {
            continue;
        }
        let mut children = Vec::new();
        match ty.source.type_def {
            TypeDef::Composite(fields) => {
                collect_field_value_targets(model, &fields, &mut children)?;
            }
            TypeDef::Variant(variants) => {
                for variant in &variants {
                    let variant = variant.map_err(|_err| LowerError::Malformed)?;
                    collect_field_value_targets(model, &variant.fields, &mut children)?;
                }
            }
            TypeDef::Tuple(items) => {
                for item in &items {
                    let item_id = item.map_err(|_err| LowerError::Malformed)?;
                    push_value_target(model, item_id, &mut children)?;
                }
            }
            TypeDef::Array { len, ty: elem } if len > 0 => {
                push_value_target(model, elem, &mut children)?;
            }
            TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {}
        }
        let _: Option<Vec<TypeId>> = edges.insert(canonical, children);
    }
    Ok(edges)
}

/// Collects by-value canonical targets of `fields`.
fn collect_field_value_targets(
    model: &Model<'_>,
    fields: &bittensor_metadata::registry::field::Fields<'_>,
    output: &mut Vec<TypeId>,
) -> Result<(), LowerError> {
    for field in fields {
        let field = field.map_err(|_err| LowerError::Malformed)?;
        push_value_target(model, field.ty, output)?;
    }
    Ok(())
}

/// Pushes the unwrapped canonical by-value target of `id` into `output` when `id` is not broken
/// by a slice, string, or `Option` pointer.
fn push_value_target(
    model: &Model<'_>,
    id: TypeId,
    output: &mut Vec<TypeId>,
) -> Result<(), LowerError> {
    if !model.type_carries_data(id).map_err(|_err| LowerError::Malformed)?
        || header::builtins::is_raw_byte_sequence(model, id)?
        || header::builtins::is_string_type(model, id)?
    {
        return Ok(());
    }
    let (unwrapped, _) = header::builtins::unwrap_transparent(model, id)?;
    let canonical = model.canonical_id(unwrapped);
    if header::builtins::match_builtin(model, canonical).is_some()
        || header::builtins::match_option(model, canonical).is_some()
    {
        return Ok(());
    }
    let Some(ty) = model.type_by_id(canonical) else { return Err(LowerError::Malformed) };
    if matches!(ty.source.type_def, TypeDef::Sequence(_)) {
        return Ok(());
    }
    output.push(canonical);
    Ok(())
}

/// Finds a canonical `TypeId` participating in any remaining by-value cycle outside `targets`.
fn find_cycle_breaker(
    edges: &BTreeMap<TypeId, Vec<TypeId>>,
    targets: &BTreeSet<TypeId>,
) -> Option<TypeId> {
    let mut marks: BTreeMap<TypeId, VisitMark> = BTreeMap::new();
    for &node in edges.keys() {
        if targets.contains(&node) {
            continue;
        }
        if let Some(found) = dfs_find_cycle(node, edges, targets, &mut marks) {
            return Some(found);
        }
    }
    None
}

/// Iterative DFS cycle finder for [`find_cycle_breaker`].
fn dfs_find_cycle(
    start: TypeId,
    edges: &BTreeMap<TypeId, Vec<TypeId>>,
    targets: &BTreeSet<TypeId>,
    marks: &mut BTreeMap<TypeId, VisitMark>,
) -> Option<TypeId> {
    if marks.get(&start).copied().unwrap_or(VisitMark::Unseen) == VisitMark::Done {
        return None;
    }
    let _: Option<VisitMark> = marks.insert(start, VisitMark::Visiting);
    let mut stack: Vec<(TypeId, usize)> = vec![(start, 0)];
    // Bound: each node enters `stack` once and each outgoing edge is checked once.
    while let Some((node, edge_index)) = stack.last_mut() {
        let current = *node;
        let step = *edge_index;
        let next_child = edges.get(&current).and_then(|children| children.get(step)).copied();
        if let Some(child) = next_child {
            *edge_index = step.saturating_add(1);
            if targets.contains(&child) || !edges.contains_key(&child) {
                continue;
            }
            match marks.get(&child).copied().unwrap_or(VisitMark::Unseen) {
                VisitMark::Done => {}
                VisitMark::Visiting => return Some(child),
                VisitMark::Unseen => {
                    let _: Option<VisitMark> = marks.insert(child, VisitMark::Visiting);
                    stack.push((child, 0));
                }
            }
            continue;
        }
        let _: Option<(TypeId, usize)> = stack.pop();
        let _: Option<VisitMark> = marks.insert(current, VisitMark::Done);
    }
    None
}
