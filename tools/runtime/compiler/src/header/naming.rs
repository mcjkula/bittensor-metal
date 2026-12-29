//! Minimal collision-driven C type naming, canonical structural generic naming, and short
//! non-stuttering operation naming.

extern crate alloc;

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};

use bittensor_metadata::depth::Depth;
use bittensor_metadata::query;
use bittensor_metadata::registry::bits::{BitOrder, BitSequenceDef, BitStore};
use bittensor_metadata::registry::{TypeDef, TypeId};

use crate::header::{self, LowerError, builtins};
use crate::model::operation::{Operation, OperationKind};
use crate::model::{Model, PathOwnership, Type};
use crate::names::{self, Case, RuntimeName};
use crate::{cast, growth};

/// Whether a lowered C type serves an encoder input or a decoded output view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Role {
    /// An encoder reads this carrier.
    Input,
    /// A decoder writes this carrier.
    View,
}

/// Whether an operation retains or omits a redundant pallet prefix matching the runtime stem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PalletPrefix {
    /// Include the pallet namespace in the operation's generated names.
    Include,
    /// Omit the redundant pallet namespace matching `{stem}` or `{stem}_module`.
    Omit,
}

/// Whether the model contains one or multiple distinct bit-sequence store/order formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BitFormatMultiplicity {
    /// At most one distinct bit-sequence format occurs in the model.
    Single,
    /// Two or more distinct bit-sequence formats occur in the model.
    Multiple,
}

/// Module segments skipped during preferred minimal qualification when a crate segment exists.
const BOILERPLATE_SEGMENTS: [&str; 5] = ["pallet", "types", "generic", "error", "app"];

/// Reserved structural type tails owned by every generated runtime header.
const STRUCTURAL_TAILS: [&str; 3] = ["ExtrinsicCursor", "TransactionExtensions", "BitSequence"];

/// Precomputed C naming tables for all scale-info types and operations in one model.
#[derive(Debug)]
pub(crate) struct NameTable {
    /// Short `PascalCase` names (without `type_prefix`) for path-owning types, indexed by model
    /// position.
    path_names: Vec<Option<String>>,
    /// Base `PascalCase` names (without `type_prefix`) for non-transparent `Anonymous` types with
    /// non-empty scale-info paths, indexed by model position.
    generic_bases: Vec<Option<String>>,
    /// Resolved monomorphized `PascalCase` names (without `type_prefix`) for generic path-reused
    /// types, indexed by model position.
    generic_names: Vec<Option<String>>,
    /// Whether each model type needs a distinct `View` layout different from its `Input` layout.
    distinct_view: Vec<bool>,
    /// Whether each model type is reachable from any input (propagated to canonical owners).
    reachable_from_input: Vec<bool>,
    /// Whether each model type is reachable from any decoded output.
    reachable_from_output: Vec<bool>,
    /// Whether the model contains more than one distinct bit-sequence format.
    bit_formats: BitFormatMultiplicity,
}

/// Precomputed operation names for one operation of the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SpelledOperation {
    /// Encoder function name, when the operation encodes inputs.
    pub encode_fn: Option<String>,
    /// Decoder function name, when the operation decodes outputs.
    pub decode_fn: Option<String>,
    /// `PascalCase` base (with `type_prefix`) for the operation's argument/key/input struct.
    pub input_struct: Option<String>,
    /// `UPPER_SNAKE_CASE` base (with `macro_prefix`) for call size macros.
    pub call_macro_base: Option<String>,
}

/// Name pools used when testing whether shortening a redundant pallet prefix causes a collision.
struct OperationPools {
    /// Function names owned by non-redundant operations.
    functions: BTreeSet<String>,
    /// Input struct names owned by non-redundant operations.
    structs: BTreeSet<String>,
    /// Call macro bases owned by non-redundant operations.
    macros: BTreeSet<String>,
    /// Candidate shortened name counts across redundant-pallet operations.
    short_counts: BTreeMap<String, usize>,
}

impl NameTable {
    /// Derives all minimal collision-driven type names and input/view split facts for `model`.
    pub(crate) fn build(model: &Model<'_>, runtime_name: &RuntimeName) -> Result<Self, LowerError> {
        let count = model.types.len();
        let reachable_from_input = compute_input_reach(model)?;
        let reachable_from_output = compute_output_reach(model)?;
        let distinct_view = compute_distinct_view(model)?;
        let bit_formats = bit_format_multiplicity(model)?;
        let ResolvedPathTables { path_names, generic_bases } =
            resolve_path_names(model, runtime_name)?;
        let mut table = Self {
            path_names,
            generic_bases,
            generic_names: vec![None; count],
            distinct_view,
            reachable_from_input,
            reachable_from_output,
            bit_formats,
        };
        table.resolve_generic_monomorphs(model)?;
        Ok(table)
    }

    /// Returns whether `id` has a distinct C layout in `Role::View` compared to `Role::Input`.
    pub(crate) fn needs_distinct_view(&self, model: &Model<'_>, id: TypeId) -> bool {
        let canonical = model.canonical_id(id);
        match model.type_index(canonical) {
            Some(index) => {
                self.distinct_view.get(cast::widen_u32_to_usize(index)).copied().unwrap_or(false)
            }
            None => false,
        }
    }

    /// Returns whether `id` needs a `View` suffix when emitted in `role`.
    pub(crate) fn uses_view_suffix(&self, model: &Model<'_>, id: TypeId, role: Role) -> bool {
        if role != Role::View {
            return false;
        }
        let canonical = model.canonical_id(id);
        let Some(ty) = model.type_by_id(canonical) else { return false };
        let input_reached = match model.type_index(canonical) {
            Some(index) => self
                .reachable_from_input
                .get(cast::widen_u32_to_usize(index))
                .copied()
                .unwrap_or(false),
            None => false,
        };
        let both_roles = input_reached && self.is_output_reachable(model, canonical);
        self.needs_distinct_view(model, canonical) && (both_roles || ty.recursive)
    }

    /// Returns whether `id` is reachable from any decoded output.
    pub(crate) fn is_output_reachable(&self, model: &Model<'_>, id: TypeId) -> bool {
        let canonical = model.canonical_id(id);
        match model.type_index(canonical) {
            Some(index) => self
                .reachable_from_output
                .get(cast::widen_u32_to_usize(index))
                .copied()
                .unwrap_or(false),
            None => false,
        }
    }

    /// Returns the short `PascalCase` name (without `Bt<Stem>`) for `id` in `role`.
    pub(crate) fn short_pascal(
        &self,
        model: &Model<'_>,
        id: TypeId,
        role: Role,
    ) -> Result<String, LowerError> {
        self.short_pascal_at(model, id, role, Depth::ROOT)
    }

    /// Returns the full C identifier (`Bt<Stem><Short>`) for a generated type `id` in `role`.
    pub(crate) fn full_c_name(
        &self,
        model: &Model<'_>,
        runtime_name: &RuntimeName,
        id: TypeId,
        role: Role,
    ) -> Result<String, LowerError> {
        let short = self.short_pascal(model, id, role)?;
        Ok(format!("{}{short}", runtime_name.type_prefix))
    }

    /// Recursive worker for [`Self::short_pascal`].
    fn short_pascal_at(
        &self,
        model: &Model<'_>,
        id: TypeId,
        role: Role,
        depth: Depth,
    ) -> Result<String, LowerError> {
        let (container_unwrapped, _) = builtins::unwrap_container(model, id)?;
        if builtins::is_raw_byte_sequence(model, container_unwrapped)? {
            return Ok(String::from("Bytes"));
        }
        if builtins::is_string_type(model, container_unwrapped)? {
            return Ok(String::from("Str"));
        }
        let (unwrapped, _) = builtins::unwrap_transparent(model, container_unwrapped)?;
        let canonical = model.canonical_id(unwrapped);
        let ty = model.type_by_id(canonical).ok_or(LowerError::Malformed)?;
        if ty.fixed_size == Some(0) && !ty.has_path() {
            return Ok(String::from("Unit"));
        }
        if let Some(builtin) = builtins::match_builtin(model, canonical) {
            return Ok(String::from(builtin.short_pascal()));
        }
        if let Some(opt) = builtins::match_option(model, canonical) {
            return self.option_short_pascal(model, opt.some_ty, role, depth);
        }
        if let Some(result_parts) = builtins::match_result(model, canonical) {
            return self.result_short_pascal(
                model,
                result_parts.ok_ty,
                result_parts.err_ty,
                role,
                depth,
            );
        }
        if let Some(named) = self.named_short_pascal(model, canonical, role) {
            return Ok(named);
        }
        self.structural_short_pascal(model, canonical, ty, role, depth)
    }

    /// Returns the short name of a path-owning or monomorphized generic type, if registered.
    fn named_short_pascal(
        &self,
        model: &Model<'_>,
        canonical: TypeId,
        role: Role,
    ) -> Option<String> {
        let index = cast::widen_u32_to_usize(model.type_index(canonical)?);
        let base = match self.path_names.get(index).and_then(Option::as_deref) {
            Some(name) => name,
            None => self.generic_names.get(index).and_then(Option::as_deref)?,
        };
        if role == Role::View
            && let Some(ty) = model.types.get(index)
            && is_cursor_type_def(model, ty)
        {
            return if base.ends_with("Cursor") {
                Some(String::from(base))
            } else {
                Some(format!("{base}Cursor"))
            };
        }
        if self.uses_view_suffix(model, canonical, role) && !base.ends_with("View") {
            Some(format!("{base}View"))
        } else {
            Some(String::from(base))
        }
    }

    /// Returns the short `PascalCase` name for `Option<some_ty>`.
    fn option_short_pascal(
        &self,
        model: &Model<'_>,
        some_ty: TypeId,
        role: Role,
        depth: Depth,
    ) -> Result<String, LowerError> {
        let carries = model.type_carries_data(some_ty).map_err(|_err| LowerError::Malformed)?;
        if !carries {
            return Ok(String::from("OptUnit"));
        }
        let next = depth.descend().map_err(|_err| LowerError::NestingTooDeep)?;
        let inner = self.short_pascal_at(model, some_ty, role, next)?;
        Ok(format!("Opt{inner}"))
    }

    /// Returns the short `PascalCase` name for `Result<ok_ty, err_ty>`.
    fn result_short_pascal(
        &self,
        model: &Model<'_>,
        ok_ty: TypeId,
        err_ty: TypeId,
        role: Role,
        depth: Depth,
    ) -> Result<String, LowerError> {
        let next = depth.descend().map_err(|_err| LowerError::NestingTooDeep)?;
        let ok = if model.type_carries_data(ok_ty).map_err(|_err| LowerError::Malformed)? {
            self.short_pascal_at(model, ok_ty, role, next)?
        } else {
            String::from("Unit")
        };
        let failure = if model.type_carries_data(err_ty).map_err(|_err| LowerError::Malformed)? {
            self.short_pascal_at(model, err_ty, role, next)?
        } else {
            String::from("Unit")
        };
        Ok(format!("Result{ok}{failure}"))
    }

    /// Returns the short `PascalCase` name for an unnamed structural definition.
    fn structural_short_pascal(
        &self,
        model: &Model<'_>,
        canonical: TypeId,
        ty: &Type<'_>,
        role: Role,
        depth: Depth,
    ) -> Result<String, LowerError> {
        let next = depth.descend().map_err(|_err| LowerError::NestingTooDeep)?;
        match ty.source.type_def {
            TypeDef::Primitive(primitive) => {
                Ok(String::from(builtins::primitive_short_pascal(primitive)))
            }
            TypeDef::Sequence(elem) => {
                let suffix = match role {
                    Role::Input => "Slice",
                    Role::View => "Cursor",
                };
                if model.canonical_id(elem) == canonical || (ty.recursive && depth.level() > 0) {
                    let index = model.type_index(canonical).ok_or(LowerError::Malformed)?;
                    return Ok(format!("Type{index}{suffix}"));
                }
                let elem_short = self.short_pascal_at(model, elem, role, next)?;
                Ok(format!("{elem_short}{suffix}"))
            }
            TypeDef::Array { len: 0, ty: _ } => Ok(String::from("Unit")),
            TypeDef::Array { len, ty: elem } => {
                let elem_ty = model.type_by_id(elem).ok_or(LowerError::Malformed)?;
                if role == Role::View && elem_ty.fixed_size.is_none() {
                    let elem_short = self.short_pascal_at(model, elem, role, next)?;
                    return Ok(format!("{elem_short}Cursor"));
                }
                if !elem_ty.has_path()
                    && elem_ty.source.type_def
                        == TypeDef::Primitive(bittensor_metadata::registry::Primitive::U8)
                {
                    return Ok(format!("Bytes{len}"));
                }
                let elem_short = self.short_pascal_at(model, elem, role, next)?;
                Ok(format!("{elem_short}Array{len}"))
            }
            TypeDef::Tuple(items) => self.tuple_short_pascal(model, &items, role, next),
            TypeDef::BitSequence(bits) => bit_sequence_short_name(model, bits, self.bit_formats),
            TypeDef::Composite(_) | TypeDef::Variant(_) => {
                let index = model.type_index(canonical).ok_or(LowerError::Malformed)?;
                let suffix =
                    if self.uses_view_suffix(model, canonical, role) { "View" } else { "" };
                Ok(format!("Type{index}{suffix}"))
            }
            TypeDef::Compact(_) => Err(LowerError::Malformed),
        }
    }

    /// Returns the short `PascalCase` name for a tuple.
    fn tuple_short_pascal(
        &self,
        model: &Model<'_>,
        items: &bittensor_metadata::registry::TypeIds<'_>,
        role: Role,
        depth: Depth,
    ) -> Result<String, LowerError> {
        let mut name = String::from("Tuple");
        for item in items {
            let item_id = item.map_err(|_err| LowerError::Malformed)?;
            if !model.type_carries_data(item_id).map_err(|_err| LowerError::Malformed)? {
                continue;
            }
            let piece = self.short_pascal_at(model, item_id, role, depth)?;
            name.push_str(&piece);
        }
        if name == "Tuple" {
            return Ok(String::from("Unit"));
        }
        Ok(name)
    }

    /// Resolves monomorphized names for `Anonymous` types with shared non-empty scale-info paths
    /// (such as `PerDispatchClass`, `IdAmount`, `ExecutionInfoV2`, `ContractResult`).
    fn resolve_generic_monomorphs(&mut self, model: &Model<'_>) -> Result<(), LowerError> {
        let mut groups: BTreeMap<&[&[u8]], Vec<usize>> = BTreeMap::new();
        for (index, ty) in model.types.iter().enumerate() {
            if self.generic_bases.get(index).and_then(Option::as_ref).is_some() {
                groups.entry(&ty.path).or_insert(Vec::new()).push(index);
            }
        }
        for members in groups.into_values() {
            self.name_generic_group(model, &members)?;
        }
        Ok(())
    }

    /// Names each member of one path-reused generic group using its distinguishing field type(s).
    fn name_generic_group(
        &mut self,
        model: &Model<'_>,
        members: &[usize],
    ) -> Result<(), LowerError> {
        let mut field_lists: Vec<Vec<TypeId>> = Vec::with_capacity(members.len());
        for &index in members {
            let ty = model.types.get(index).ok_or(LowerError::Malformed)?;
            field_lists.push(data_field_types(model, ty)?);
        }
        let differing = differing_positions(&field_lists);
        for (position, &index) in members.iter().enumerate() {
            let base = self
                .generic_bases
                .get(index)
                .and_then(Option::as_deref)
                .ok_or(LowerError::Malformed)?;
            let fields = field_lists.get(position).ok_or(LowerError::Malformed)?;
            let mut candidate = String::from(base);
            if let Some(&first_diff) = differing.first()
                && let Some(&field_ty) = fields.get(first_diff)
            {
                let argument = self.short_pascal_at(model, field_ty, Role::Input, Depth::ROOT)?;
                candidate.push_str(&argument);
            }
            let deduped = names::dedup_pascal(&candidate);
            *self.generic_names.get_mut(index).ok_or(LowerError::Malformed)? = Some(deduped);
        }
        self.disambiguate_generic_ties(model, members, &field_lists, &differing)
    }

    /// Breaks any remaining ties within one monomorphized generic group using extra differing
    /// fields or the model index.
    fn disambiguate_generic_ties(
        &mut self,
        model: &Model<'_>,
        members: &[usize],
        field_lists: &[Vec<TypeId>],
        differing: &[usize],
    ) -> Result<(), LowerError> {
        let mut used: BTreeSet<String> = BTreeSet::new();
        for (position, &index) in members.iter().enumerate() {
            let current = self
                .generic_names
                .get(index)
                .and_then(Option::as_ref)
                .cloned()
                .ok_or(LowerError::Malformed)?;
            if used.insert(current.clone()) {
                continue;
            }
            let fields = field_lists.get(position).ok_or(LowerError::Malformed)?;
            let mut refined = current;
            for &diff_pos in differing.iter().skip(1) {
                if let Some(&field_ty) = fields.get(diff_pos) {
                    let argument =
                        self.short_pascal_at(model, field_ty, Role::Input, Depth::ROOT)?;
                    refined.push_str(&argument);
                }
            }
            refined = names::dedup_pascal(&refined);
            if !used.insert(refined.clone()) {
                refined = format!("{refined}{index}");
                let _: bool = used.insert(refined.clone());
            }
            *self.generic_names.get_mut(index).ok_or(LowerError::Malformed)? = Some(refined);
        }
        Ok(())
    }
}

/// Finds field indices whose types differ across `field_lists`.
fn differing_positions(field_lists: &[Vec<TypeId>]) -> Vec<usize> {
    let max_fields = field_lists.iter().map(Vec::len).max().unwrap_or(0);
    let mut differing = Vec::new();
    for position in 0..max_fields {
        let first = field_lists.first().and_then(|list| list.get(position)).copied();
        if field_lists.iter().any(|list| list.get(position).copied() != first) {
            differing.push(position);
        }
    }
    differing
}

/// Derives short non-stuttering names for every operation of `model`, omitting redundant
/// `{stem}` / `{stem}_module` pallet prefixes unless doing so causes a collision.
pub(crate) fn spell_operations(
    model: &Model<'_>,
    runtime_name: &RuntimeName,
) -> Result<Vec<SpelledOperation>, LowerError> {
    let count = model.operations.len();
    let api_namespaces = resolve_api_namespaces(model)?;
    let prefix_modes = resolve_redundant_pallets(model, runtime_name)?;
    let mut output = growth::with_room(count, count).map_err(LowerError::Growth)?;
    // reason: `prefix_modes` and `api_namespaces` have one entry per model operation.
    for ((operation, &prefix_mode), api_ns) in
        model.operations.iter().zip(&prefix_modes).zip(&api_namespaces)
    {
        let spelled = spell_one_operation(operation, runtime_name, prefix_mode, api_ns.as_deref())?;
        growth::push(&mut output, spelled, count).map_err(LowerError::Growth)?;
    }
    Ok(output)
}

/// Computes short runtime API trait namespaces by stripping `_runtime_api` when collision-free.
fn resolve_api_namespaces(model: &Model<'_>) -> Result<Vec<Option<String>>, LowerError> {
    let mut raw_map: BTreeMap<String, BTreeSet<Vec<u8>>> = BTreeMap::new();
    let mut originals: Vec<Option<String>> = Vec::with_capacity(model.operations.len());
    for operation in &model.operations {
        if operation.kind() != OperationKind::RuntimeApi {
            originals.push(None);
            continue;
        }
        let snake =
            names::identifier(operation.name.namespace, Case::Snake).map_err(LowerError::Name)?;
        let stripped = strip_runtime_api_suffix(&snake);
        let _: bool = raw_map
            .entry(String::from(stripped))
            .or_insert(BTreeSet::new())
            .insert(Vec::from(operation.name.namespace));
        originals.push(Some(snake));
    }
    let mut resolved = Vec::with_capacity(model.operations.len());
    for entry in originals {
        let Some(snake) = entry else {
            resolved.push(None);
            continue;
        };
        let stripped = strip_runtime_api_suffix(&snake);
        let distinct = match raw_map.get(stripped) {
            Some(set) => set.len(),
            None => 0,
        };
        let chosen = if distinct == 1 { String::from(stripped) } else { snake };
        resolved.push(Some(chosen));
    }
    Ok(resolved)
}

/// Strips a trailing `_runtime_api` suffix from `snake` if non-empty bytes remain.
fn strip_runtime_api_suffix(snake: &str) -> &str {
    match snake.strip_suffix("_runtime_api") {
        Some(prefix) if !prefix.is_empty() => prefix,
        Some(_) | None => snake,
    }
}

/// Determines per operation whether omitting a redundant `{stem}` / `{stem}_module` pallet prefix
/// is collision-free across all operations and base `include/bittensor.h` symbols.
fn resolve_redundant_pallets(
    model: &Model<'_>,
    runtime_name: &RuntimeName,
) -> Result<Vec<PalletPrefix>, LowerError> {
    let stem = runtime_name.stem.as_str();
    let module_stem = format!("{stem}_module");
    let mut pools = OperationPools {
        functions: BTreeSet::new(),
        structs: BTreeSet::new(),
        macros: BTreeSet::new(),
        short_counts: BTreeMap::new(),
    };
    let mut candidates = vec![PalletPrefix::Include; model.operations.len()];
    for (index, operation) in model.operations.iter().enumerate() {
        if !is_pallet_scoped_kind(operation.kind()) {
            continue;
        }
        let ns_snake =
            names::identifier(operation.name.namespace, Case::Snake).map_err(LowerError::Name)?;
        if ns_snake == stem || ns_snake == module_stem {
            *candidates.get_mut(index).ok_or(LowerError::Malformed)? = PalletPrefix::Omit;
            let short = spell_one_operation(operation, runtime_name, PalletPrefix::Omit, None)?;
            count_spelled(&short, &mut pools.short_counts);
        } else {
            let spelled =
                spell_one_operation(operation, runtime_name, PalletPrefix::Include, None)?;
            record_spelled(&spelled, &mut pools);
        }
    }
    let mut accepted = vec![PalletPrefix::Include; model.operations.len()];
    // reason: `candidates` and `accepted` have one entry per operation.
    for ((operation, &candidate), slot) in
        model.operations.iter().zip(&candidates).zip(&mut accepted)
    {
        if candidate != PalletPrefix::Omit {
            continue;
        }
        let short = spell_one_operation(operation, runtime_name, PalletPrefix::Omit, None)?;
        if !spelled_collides(&short, &pools) {
            *slot = PalletPrefix::Omit;
        }
    }
    Ok(accepted)
}

/// Returns whether `kind` uses a pallet namespace prefix that can match the runtime stem.
const fn is_pallet_scoped_kind(kind: OperationKind) -> bool {
    matches!(
        kind,
        OperationKind::Call
            | OperationKind::Storage
            | OperationKind::Constant
            | OperationKind::Event
            | OperationKind::PalletError
    )
}

/// Inserts an operation's function, struct, and macro names into `pools`.
fn record_spelled(spelled: &SpelledOperation, pools: &mut OperationPools) {
    if let Some(name) = &spelled.encode_fn {
        let _: bool = pools.functions.insert(name.clone());
    }
    if let Some(name) = &spelled.decode_fn {
        let _: bool = pools.functions.insert(name.clone());
    }
    if let Some(name) = &spelled.input_struct {
        let _: bool = pools.structs.insert(name.clone());
    }
    if let Some(name) = &spelled.call_macro_base {
        let _: bool = pools.macros.insert(name.clone());
    }
}

/// Counts occurrences of candidate shortened names among redundant-pallet operations.
fn count_spelled(spelled: &SpelledOperation, counts: &mut BTreeMap<String, usize>) {
    for name in [
        spelled.encode_fn.as_ref(),
        spelled.decode_fn.as_ref(),
        spelled.input_struct.as_ref(),
        spelled.call_macro_base.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        let entry = counts.entry(name.clone()).or_insert(0);
        *entry = entry.saturating_add(1);
    }
}

/// Returns whether a candidate shortened operation collides with any other operation or base header
/// symbol.
fn spelled_collides(short: &SpelledOperation, pools: &OperationPools) -> bool {
    for name in [short.encode_fn.as_ref(), short.decode_fn.as_ref()].into_iter().flatten() {
        if pools.functions.contains(name)
            || builtins::is_reserved_base_function(name)
            || pools.short_counts.get(name).copied().unwrap_or(0) > 1
        {
            return true;
        }
    }
    if let Some(name) = &short.input_struct
        && (pools.structs.contains(name)
            || builtins::is_reserved_base_type(name)
            || pools.short_counts.get(name).copied().unwrap_or(0) > 1)
    {
        return true;
    }
    if let Some(base) = &short.call_macro_base {
        let bytes_macro = format!("{base}_BYTES");
        let max_macro = format!("{base}_MAX_BYTES");
        let reserved = builtins::is_reserved_base_macro(&bytes_macro)
            || builtins::is_reserved_base_macro(&max_macro);
        let duplicate = pools.short_counts.get(base).copied().unwrap_or(0) > 1;
        if pools.macros.contains(base) || reserved || duplicate {
            return true;
        }
    }
    false
}

/// Spells the function, struct, and macro names of one operation.
fn spell_one_operation(
    operation: &Operation<'_>,
    runtime_name: &RuntimeName,
    prefix_mode: PalletPrefix,
    api_namespace: Option<&str>,
) -> Result<SpelledOperation, LowerError> {
    let op_snake =
        names::identifier(operation.name.operation, Case::Snake).map_err(LowerError::Name)?;
    let op_pascal =
        names::identifier(operation.name.operation, Case::Pascal).map_err(LowerError::Name)?;
    let op_upper =
        names::identifier(operation.name.operation, Case::Upper).map_err(LowerError::Name)?;
    let ns_snake = match api_namespace {
        Some(custom) => String::from(custom),
        None => {
            names::identifier(operation.name.namespace, Case::Snake).map_err(LowerError::Name)?
        }
    };
    let ns_pascal =
        names::identifier(ns_snake.as_bytes(), Case::Pascal).map_err(LowerError::Name)?;
    let ns_upper = names::identifier(ns_snake.as_bytes(), Case::Upper).map_err(LowerError::Name)?;
    let parts = OperationParts {
        op_snake,
        op_pascal,
        op_upper,
        ns_snake,
        ns_pascal,
        ns_upper,
        prefix_mode,
    };
    Ok(assemble_operation(operation.kind(), runtime_name, &parts))
}

/// Pre-spelled namespace and operation fragments in the three C cases.
struct OperationParts {
    /// Operation name in `snake_case`.
    op_snake: String,
    /// Operation name in `PascalCase`.
    op_pascal: String,
    /// Operation name in `UPPER_SNAKE_CASE`.
    op_upper: String,
    /// Namespace in `snake_case`.
    ns_snake: String,
    /// Namespace in `PascalCase`.
    ns_pascal: String,
    /// Namespace in `UPPER_SNAKE_CASE`.
    ns_upper: String,
    /// Whether the pallet namespace is omitted.
    prefix_mode: PalletPrefix,
}

/// Assembles the [`SpelledOperation`] of `kind` from `parts`.
fn assemble_operation(
    kind: OperationKind,
    runtime_name: &RuntimeName,
    parts: &OperationParts,
) -> SpelledOperation {
    let fn_prefix = &runtime_name.fn_prefix;
    let ty_prefix = &runtime_name.type_prefix;
    let macro_prefix = &runtime_name.macro_prefix;
    let (fn_body, ty_body, macro_body) = match parts.prefix_mode {
        PalletPrefix::Omit => {
            (parts.op_snake.clone(), parts.op_pascal.clone(), parts.op_upper.clone())
        }
        PalletPrefix::Include => (
            format!("{}_{}", parts.ns_snake, parts.op_snake),
            format!("{}{}", parts.ns_pascal, parts.op_pascal),
            format!("{}_{}", parts.ns_upper, parts.op_upper),
        ),
    };
    match kind {
        OperationKind::Call => SpelledOperation {
            encode_fn: Some(format!("{fn_prefix}call_{fn_body}_encode")),
            decode_fn: None,
            input_struct: Some(format!("{ty_prefix}{ty_body}Args")),
            call_macro_base: Some(format!("{macro_prefix}{macro_body}")),
        },
        OperationKind::Storage => SpelledOperation {
            encode_fn: Some(format!("{fn_prefix}storage_{fn_body}_encode")),
            decode_fn: Some(format!("{fn_prefix}storage_{fn_body}_decode")),
            input_struct: Some(format!("{ty_prefix}{ty_body}Key")),
            call_macro_base: None,
        },
        OperationKind::Constant => SpelledOperation {
            encode_fn: None,
            decode_fn: Some(format!("{fn_prefix}constant_{fn_body}_decode")),
            input_struct: None,
            call_macro_base: None,
        },
        OperationKind::Event => SpelledOperation {
            encode_fn: None,
            decode_fn: Some(pallet_decode_fn(fn_prefix, "event", parts)),
            input_struct: None,
            call_macro_base: None,
        },
        OperationKind::PalletError => SpelledOperation {
            encode_fn: None,
            decode_fn: Some(pallet_decode_fn(fn_prefix, "error", parts)),
            input_struct: None,
            call_macro_base: None,
        },
        OperationKind::RuntimeApi | OperationKind::ViewFunction => {
            assemble_query_operation(kind, fn_prefix, ty_prefix, parts)
        }
        OperationKind::Extension => SpelledOperation {
            encode_fn: Some(format!("{fn_prefix}extension_{}_encode", parts.op_snake)),
            decode_fn: None,
            input_struct: Some(format!("{ty_prefix}{}Input", parts.op_pascal)),
            call_macro_base: None,
        },
        OperationKind::CustomValue => SpelledOperation {
            encode_fn: None,
            decode_fn: Some(format!("{fn_prefix}custom_{}_decode", parts.op_snake)),
            input_struct: None,
            call_macro_base: None,
        },
        OperationKind::Extrinsic => SpelledOperation {
            encode_fn: None,
            decode_fn: None,
            input_struct: None,
            call_macro_base: None,
        },
    }
}

/// Formats a pallet-scoped event or error decoder function name.
fn pallet_decode_fn(fn_prefix: &str, family: &str, parts: &OperationParts) -> String {
    match parts.prefix_mode {
        PalletPrefix::Omit => format!("{fn_prefix}{family}_decode"),
        PalletPrefix::Include => format!("{fn_prefix}{family}_{}_decode", parts.ns_snake),
    }
}

/// Assembles a runtime API or view function [`SpelledOperation`].
fn assemble_query_operation(
    kind: OperationKind,
    fn_prefix: &str,
    ty_prefix: &str,
    parts: &OperationParts,
) -> SpelledOperation {
    let family = if kind == OperationKind::RuntimeApi { "api" } else { "view" };
    SpelledOperation {
        encode_fn: Some(format!(
            "{fn_prefix}{family}_{}_{}_encode",
            parts.ns_snake, parts.op_snake
        )),
        decode_fn: Some(format!(
            "{fn_prefix}{family}_{}_{}_decode",
            parts.ns_snake, parts.op_snake
        )),
        input_struct: Some(format!("{ty_prefix}{}{}Input", parts.ns_pascal, parts.op_pascal)),
        call_macro_base: None,
    }
}

/// One unique scale-info path participating in minimal collision-driven qualification.
struct PathGroupEntry<'model, 'metadata> {
    /// All path segments borrowed from `model.types`.
    path: &'model [&'metadata [u8]],
    /// Model indices that share this path (one for `Owner`, multiple for generic `Anonymous`).
    indices: Vec<usize>,
    /// Whether this path belongs to a path-owning type (`true`) or an `Anonymous` generic group.
    is_owner: bool,
}

/// Resolved path-owning and generic-base short name tables.
struct ResolvedPathTables {
    /// Short `PascalCase` names for path-owning types.
    path_names: Vec<Option<String>>,
    /// Base `PascalCase` names for monomorphized generic groups.
    generic_bases: Vec<Option<String>>,
}

/// Resolves minimal collision-driven short `PascalCase` names for all path-owning types and
/// generic path-reused bases, keeping verbatim upstream terminal names (no `NAME-8` stripping).
fn resolve_path_names(
    model: &Model<'_>,
    runtime_name: &RuntimeName,
) -> Result<ResolvedPathTables, LowerError> {
    let by_terminal = group_paths_by_terminal(model)?;
    let mut path_names = vec![None; model.types.len()];
    let mut generic_bases = vec![None; model.types.len()];
    let mut taken: BTreeSet<String> =
        STRUCTURAL_TAILS.iter().map(|&name| String::from(name)).collect();
    for (terminal, group) in &by_terminal {
        if group.len() == 1
            && let Some(sole) = group.first()
            && !is_reserved_tail(runtime_name, terminal, &taken)
        {
            let _: bool = taken.insert(terminal.clone());
            assign_group_name(sole, terminal, &mut path_names, &mut generic_bases)?;
        }
    }
    for (terminal, group) in &by_terminal {
        if group.len() == 1
            && let Some(sole) = group.first()
            && assigned(sole, &path_names, &generic_bases)
        {
            continue;
        }
        qualify_terminal_group(
            runtime_name,
            terminal,
            group,
            &mut taken,
            &mut path_names,
            &mut generic_bases,
        )?;
    }
    Ok(ResolvedPathTables { path_names, generic_bases })
}

/// Collects non-builtin, non-transparent scale-info paths grouped by `PascalCase` terminal name.
fn group_paths_by_terminal<'model, 'metadata>(
    model: &'model Model<'metadata>,
) -> Result<BTreeMap<String, Vec<PathGroupEntry<'model, 'metadata>>>, LowerError> {
    let mut by_path: BTreeMap<&'model [&'metadata [u8]], PathGroupEntry<'model, 'metadata>> =
        BTreeMap::new();
    for (index, ty) in model.types.iter().enumerate() {
        let id = ty.source.type_id;
        let builtin_or_container = builtins::match_builtin(model, id).is_some()
            || builtins::transparent_container_inner(model, id).is_some();
        let builtin_adt = builtins::match_option(model, id).is_some()
            || builtins::match_result(model, id).is_some();
        if ty.path.is_empty() || builtin_or_container || builtin_adt {
            continue;
        }
        let is_owner = if ty.has_path() {
            true
        } else if matches!(ty.path_ownership, PathOwnership::Anonymous) && ty.fixed_size != Some(0)
        {
            false
        } else {
            continue;
        };
        match by_path.entry(&ty.path) {
            Entry::Occupied(mut slot) => slot.get_mut().indices.push(index),
            Entry::Vacant(slot) => {
                let _: &mut PathGroupEntry<'model, 'metadata> =
                    slot.insert(PathGroupEntry { path: &ty.path, indices: vec![index], is_owner });
            }
        }
    }
    let mut by_terminal: BTreeMap<String, Vec<PathGroupEntry<'model, 'metadata>>> = BTreeMap::new();
    for entry in by_path.into_values() {
        let last = entry.path.last().ok_or(LowerError::Malformed)?;
        let terminal = names::identifier(last, Case::Pascal).map_err(LowerError::Name)?;
        by_terminal.entry(terminal).or_insert(Vec::new()).push(entry);
    }
    Ok(by_terminal)
}

/// Returns whether `sole` already received an unqualified name.
fn assigned(
    sole: &PathGroupEntry<'_, '_>,
    path_names: &[Option<String>],
    generic_bases: &[Option<String>],
) -> bool {
    let Some(&first) = sole.indices.first() else { return false };
    if sole.is_owner {
        path_names.get(first).and_then(Option::as_ref).is_some()
    } else {
        generic_bases.get(first).and_then(Option::as_ref).is_some()
    }
}

/// Stores `chosen` for all model indices in `entry`.
fn assign_group_name(
    entry: &PathGroupEntry<'_, '_>,
    chosen: &str,
    path_names: &mut [Option<String>],
    generic_bases: &mut [Option<String>],
) -> Result<(), LowerError> {
    let target = if entry.is_owner { path_names } else { generic_bases };
    for &index in &entry.indices {
        *target.get_mut(index).ok_or(LowerError::Malformed)? = Some(String::from(chosen));
    }
    Ok(())
}

/// Returns whether `tail` clashes with a structural name, a taken name, or `include/bittensor.h`.
fn is_reserved_tail(runtime_name: &RuntimeName, tail: &str, taken: &BTreeSet<String>) -> bool {
    if taken.contains(tail) {
        return true;
    }
    let full = format!("{}{tail}", runtime_name.type_prefix);
    builtins::is_reserved_base_type(&full)
}

/// Candidate qualification ladder for one colliding path entry.
struct QualifierProgress {
    /// Preferred module qualifiers (boilerplate skipped, crate prefixes stripped).
    preferred: Vec<String>,
    /// Full raw module qualifiers used as fallback when preferred qualifiers collide.
    raw: Vec<String>,
    /// Number of trailing qualifiers currently prepended.
    depth: usize,
    /// Whether this entry has escalated from `preferred` to `raw`.
    escalated: bool,
}

impl QualifierProgress {
    /// Returns the candidate name at the current qualification depth.
    fn candidate(&self, terminal: &str) -> String {
        let list = if self.escalated { &self.raw } else { &self.preferred };
        build_qualified_name(list, self.depth, terminal)
    }

    /// Advances to one deeper qualifier, escalating to raw segments when preferred runs out.
    fn advance(&mut self) {
        if !self.escalated && self.depth < self.preferred.len() {
            self.depth = self.depth.saturating_add(1);
        } else if !self.escalated {
            self.escalated = true;
            self.depth = 1;
        } else if self.depth < self.raw.len() {
            self.depth = self.depth.saturating_add(1);
        }
    }
}

/// Maximum module-qualification rounds when disambiguating colliding terminal type names.
const MAX_QUALIFY_ROUNDS: usize = 32;

/// Qualifies every path sharing `terminal` with the innermost distinguishing module segment(s).
fn qualify_terminal_group(
    runtime_name: &RuntimeName,
    terminal: &str,
    group: &[PathGroupEntry<'_, '_>],
    taken: &mut BTreeSet<String>,
    path_names: &mut [Option<String>],
    generic_bases: &mut [Option<String>],
) -> Result<(), LowerError> {
    let mut progress = Vec::with_capacity(group.len());
    for entry in group {
        let (_, modules) = entry.path.split_last().ok_or(LowerError::Malformed)?;
        progress.push(QualifierProgress {
            preferred: preferred_module_qualifiers(modules)?,
            raw: raw_module_qualifiers(modules)?,
            depth: 1,
            escalated: false,
        });
    }
    let mut resolved = vec![String::new(); group.len()];
    for _round in 0_usize..MAX_QUALIFY_ROUNDS {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        // reason: `progress` and `resolved` have one entry per colliding path.
        for (item, slot) in progress.iter().zip(&mut resolved) {
            let candidate = item.candidate(terminal);
            let count = counts.entry(candidate.clone()).or_insert(0);
            *count = count.saturating_add(1);
            *slot = candidate;
        }
        let mut any_conflict = false;
        // reason: `progress` and `resolved` have one entry per colliding path.
        for (item, candidate) in progress.iter_mut().zip(&resolved) {
            let duplicate = counts.get(candidate).copied().unwrap_or(0) > 1;
            let reserved = is_reserved_tail(runtime_name, candidate, taken);
            let unchanged = group.len() > 1 && candidate == terminal;
            if duplicate || reserved || unchanged {
                any_conflict = true;
                item.advance();
            }
        }
        if !any_conflict {
            break;
        }
    }
    // reason: `group` and `resolved` have one entry per colliding path.
    for (entry, name) in group.iter().zip(&resolved) {
        let _: bool = taken.insert(name.clone());
        assign_group_name(entry, name, path_names, generic_bases)?;
    }
    Ok(())
}

/// Builds preferred `PascalCase` module qualifiers: skips boilerplate segments (`pallet`, `types`,
/// `generic`, `error`, `app`) and strips `pallet_` / `frame_` crate prefixes.
fn preferred_module_qualifiers(modules: &[&[u8]]) -> Result<Vec<String>, LowerError> {
    let mut output = Vec::new();
    for &segment in modules {
        let snake = names::identifier(segment, Case::Snake).map_err(LowerError::Name)?;
        if BOILERPLATE_SEGMENTS.contains(&snake.as_str()) {
            continue;
        }
        let trimmed = strip_crate_prefix(&snake);
        let pascal =
            names::identifier(trimmed.as_bytes(), Case::Pascal).map_err(LowerError::Name)?;
        output.push(pascal);
    }
    Ok(output)
}

/// Builds raw `PascalCase` module qualifiers without skipping or prefix stripping.
fn raw_module_qualifiers(modules: &[&[u8]]) -> Result<Vec<String>, LowerError> {
    let mut output = Vec::with_capacity(modules.len());
    for &segment in modules {
        output.push(names::identifier(segment, Case::Pascal).map_err(LowerError::Name)?);
    }
    Ok(output)
}

/// Strips a leading `pallet_` or `frame_` prefix when non-empty bytes remain.
fn strip_crate_prefix(snake: &str) -> &str {
    if let Some(rest) = snake.strip_prefix("pallet_")
        && !rest.is_empty()
    {
        return rest;
    }
    if let Some(rest) = snake.strip_prefix("frame_")
        && !rest.is_empty()
    {
        return rest;
    }
    snake
}

/// Joins the innermost `take` qualifiers from `qualifiers` with `terminal`, deduplicating adjacent
/// words.
fn build_qualified_name(qualifiers: &[String], take: usize, terminal: &str) -> String {
    let start = qualifiers.len().saturating_sub(take);
    let mut combined = String::new();
    if let Some(selected) = qualifiers.get(start..) {
        for segment in selected {
            combined.push_str(segment);
        }
    }
    combined.push_str(terminal);
    names::dedup_pascal(&combined)
}

/// Returns whether `ty` lowers to a `SeqCursor` in `Role::View`.
fn is_cursor_type_def(model: &Model<'_>, ty: &Type<'_>) -> bool {
    match ty.source.type_def {
        TypeDef::Sequence(_) => true,
        TypeDef::Array { len: _, ty: elem } => {
            model.type_by_id(elem).is_some_and(|elem_ty| elem_ty.fixed_size.is_none())
        }
        TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => false,
    }
}

/// Computes which canonical model types are reachable from any input or `outer_call`.
fn compute_input_reach(model: &Model<'_>) -> Result<Vec<bool>, LowerError> {
    let count = model.types.len();
    let mut reached = growth::with_room(count, count).map_err(LowerError::Growth)?;
    reached.resize(count, false);
    let mut pending = Vec::new();
    if model.type_index(model.outer_call).is_some() {
        growth::push(&mut pending, model.outer_call, header::MAX_DECLARATIONS)
            .map_err(LowerError::Growth)?;
    }
    for ty in &model.types {
        if ty.reachable_from_input {
            growth::push(&mut pending, ty.source.type_id, header::MAX_DECLARATIONS)
                .map_err(LowerError::Growth)?;
        }
    }
    let mut children = Vec::new();
    // Bound: each model type is marked true and pushes its children at most once.
    while let Some(id) = pending.pop() {
        let canonical = model.canonical_id(id);
        let index =
            cast::widen_u32_to_usize(model.type_index(canonical).ok_or(LowerError::Malformed)?);
        let slot = reached.get_mut(index).ok_or(LowerError::Malformed)?;
        if *slot {
            continue;
        }
        *slot = true;
        let ty = model.types.get(index).ok_or(LowerError::Malformed)?;
        children.clear();
        crate::model::analysis::definition_children(&ty.source.type_def, &mut children)
            .map_err(|_err| LowerError::Malformed)?;
        for &child in &children {
            growth::push(&mut pending, child, header::MAX_DECLARATIONS)
                .map_err(LowerError::Growth)?;
        }
    }
    Ok(reached)
}

/// Computes which model types are reachable from any operation's decoded output.
fn compute_output_reach(model: &Model<'_>) -> Result<Vec<bool>, LowerError> {
    let count = model.types.len();
    let mut reached = growth::with_room(count, count).map_err(LowerError::Growth)?;
    reached.resize(count, false);
    let mut pending = Vec::new();
    for operation in &model.operations {
        if let Some(output) = operation.output() {
            growth::push(&mut pending, output, header::MAX_DECLARATIONS)
                .map_err(LowerError::Growth)?;
        }
    }
    let mut children = Vec::new();
    // Bound: each model type is marked true and pushes its children at most once.
    while let Some(id) = pending.pop() {
        let canonical = model.canonical_id(id);
        let index =
            cast::widen_u32_to_usize(model.type_index(canonical).ok_or(LowerError::Malformed)?);
        let slot = reached.get_mut(index).ok_or(LowerError::Malformed)?;
        if *slot {
            continue;
        }
        *slot = true;
        let ty = model.types.get(index).ok_or(LowerError::Malformed)?;
        children.clear();
        crate::model::analysis::definition_children(&ty.source.type_def, &mut children)
            .map_err(|_err| LowerError::Malformed)?;
        for &child in &children {
            growth::push(&mut pending, child, header::MAX_DECLARATIONS)
                .map_err(LowerError::Growth)?;
        }
    }
    Ok(reached)
}

/// Computes via fixed-point iteration which model types have a distinct `Role::View` C layout
/// different from `Role::Input` (non-byte sequences, dynamic arrays, recursive types, or any
/// container holding one).
fn compute_distinct_view(model: &Model<'_>) -> Result<Vec<bool>, LowerError> {
    let count = model.types.len();
    let mut distinct = growth::with_room(count, count).map_err(LowerError::Growth)?;
    distinct.resize(count, false);
    for (index, ty) in model.types.iter().enumerate() {
        if is_directly_distinct_view(model, ty)? {
            *distinct.get_mut(index).ok_or(LowerError::Malformed)? = true;
        }
    }
    propagate_distinct_view(model, &mut distinct)?;
    Ok(distinct)
}

/// Returns whether `ty` itself requires a distinct `View` layout (recursive, non-byte sequence,
/// or dynamic-element array).
fn is_directly_distinct_view(model: &Model<'_>, ty: &Type<'_>) -> Result<bool, LowerError> {
    let id = ty.source.type_id;
    if builtins::match_builtin(model, id).is_some()
        || builtins::is_raw_byte_sequence(model, id)?
        || builtins::is_string_type(model, id)?
    {
        return Ok(false);
    }
    if ty.recursive {
        return Ok(true);
    }
    match ty.source.type_def {
        TypeDef::Sequence(_) => Ok(true),
        TypeDef::Array { len, ty: child } if len > 0 => {
            let child_ty = model.type_by_id(child).ok_or(LowerError::Malformed)?;
            Ok(child_ty.fixed_size.is_none())
        }
        TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Tuple(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Ok(false),
    }
}

/// Propagates `distinct_view` from data-carrying children to their enclosing types until fixed
/// point.
fn propagate_distinct_view(model: &Model<'_>, distinct: &mut [bool]) -> Result<(), LowerError> {
    let mut changed = true;
    let mut children = Vec::new();
    // Bound: each pass that sets `changed` flips at least one entry from false to true.
    while changed {
        changed = false;
        for (index, ty) in model.types.iter().enumerate() {
            if *distinct.get(index).unwrap_or(&false)
                || builtins::match_builtin(model, ty.source.type_id).is_some()
                || builtins::is_raw_byte_sequence(model, ty.source.type_id)?
            {
                continue;
            }
            children.clear();
            crate::model::analysis::definition_children(&ty.source.type_def, &mut children)
                .map_err(|_err| LowerError::Malformed)?;
            if any_child_differs(model, &children, distinct)? {
                *distinct.get_mut(index).ok_or(LowerError::Malformed)? = true;
                changed = true;
            }
        }
    }
    Ok(())
}

/// Returns whether any data-carrying child in `children` is already marked distinct in `distinct`.
fn any_child_differs(
    model: &Model<'_>,
    children: &[TypeId],
    distinct: &[bool],
) -> Result<bool, LowerError> {
    for &child in children {
        if !model.type_carries_data(child).map_err(|_err| LowerError::Malformed)? {
            continue;
        }
        let child_index =
            cast::widen_u32_to_usize(model.type_index(child).ok_or(LowerError::Malformed)?);
        if *distinct.get(child_index).unwrap_or(&false) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns whether `model` contains one or more distinct bit-sequence store/order formats.
fn bit_format_multiplicity(model: &Model<'_>) -> Result<BitFormatMultiplicity, LowerError> {
    let table = model.table();
    let mut first = None;
    for ty in &model.types {
        if let TypeDef::BitSequence(bits) = ty.source.type_def {
            let format =
                query::bit_sequence_format(&table, bits).map_err(|_err| LowerError::Malformed)?;
            match first {
                None => first = Some(format),
                Some(earlier) if earlier != format => return Ok(BitFormatMultiplicity::Multiple),
                Some(_) => {}
            }
        }
    }
    Ok(BitFormatMultiplicity::Single)
}

/// Returns the short `PascalCase` name for a bit-sequence type.
fn bit_sequence_short_name(
    model: &Model<'_>,
    bits: BitSequenceDef,
    multiplicity: BitFormatMultiplicity,
) -> Result<String, LowerError> {
    if multiplicity == BitFormatMultiplicity::Single {
        return Ok(String::from("BitSequence"));
    }
    let table = model.table();
    let format = query::bit_sequence_format(&table, bits).map_err(|_err| LowerError::Malformed)?;
    let store = match format.store {
        BitStore::U8 => "U8",
        BitStore::U16 => "U16",
        BitStore::U32 => "U32",
        BitStore::U64 => "U64",
    };
    let order = match format.order {
        BitOrder::Lsb0 => "Lsb0",
        BitOrder::Msb0 => "Msb0",
    };
    Ok(format!("BitSeq{store}{order}"))
}

/// Returns the data-carrying field types of a composite or tuple type.
fn data_field_types(model: &Model<'_>, ty: &Type<'_>) -> Result<Vec<TypeId>, LowerError> {
    let mut output = Vec::new();
    match ty.source.type_def {
        TypeDef::Composite(fields) => {
            for field in &fields {
                let field = field.map_err(|_err| LowerError::Malformed)?;
                if model.type_carries_data(field.ty).map_err(|_err| LowerError::Malformed)? {
                    output.push(field.ty);
                }
            }
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                let item = item.map_err(|_err| LowerError::Malformed)?;
                if model.type_carries_data(item).map_err(|_err| LowerError::Malformed)? {
                    output.push(item);
                }
            }
        }
        TypeDef::Variant(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => {}
    }
    Ok(output)
}
