//! Collision-driven verbatim Rust type naming directly from [`Model`].
//!
//! Preserves exact upstream scale-info terminal names (no `NAME-8` stripping) and adds minimal
//! module qualification only when two distinct scale-info types share the same terminal name.

extern crate alloc;

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{TypeDef, TypeId};

use crate::cast;
use crate::model::{Model, PathOwnership, Type};
use crate::names::{self, Case};
use crate::rust_emit::schema::{self, Builtin};
use crate::rust_emit::{self, EmitError};

/// Module segments skipped during preferred minimal qualification when a crate segment exists.
const BOILERPLATE_SEGMENTS: [&str; 5] = ["pallet", "types", "generic", "error", "app"];

/// Maximum qualification rounds when disambiguating colliding terminal names.
const MAX_QUALIFY_ROUNDS: usize = 32;

/// Reserved type identifiers that generated scale-info types may not claim bare.
const RESERVED_TYPE_NAMES: [&str; 17] = [
    "BitSequence",
    "Clone",
    "Copy",
    "Cursor",
    "Debug",
    "DecodeError",
    "Default",
    "EncodeError",
    "Eq",
    "From",
    "Iterator",
    "Option",
    "PartialEq",
    "Result",
    "RuntimeCall",
    "SignError",
    "TransactionExtensions",
];

/// Resolved base `PascalCase` names for all named, monomorphized generic, and pathless compound
/// types in [`Model`].
#[derive(Debug)]
pub(crate) struct TypeNames {
    /// Base `PascalCase` name per model type index, when the type has a nominal Rust declaration.
    base_names: Vec<Option<String>>,
    /// All claimed identifiers in `crate::types` (used to avoid suffix collisions).
    taken: BTreeSet<String>,
}

impl TypeNames {
    /// Resolves verbatim collision-driven Rust type names for `model`.
    pub(crate) fn build(
        model: &Model<'_>,
        builtins: &BTreeSet<Builtin>,
        outer_call: TypeId,
    ) -> Result<Self, EmitError> {
        let count = model.types.len();
        let mut taken = initial_reserved(builtins);
        let by_terminal = group_paths_by_terminal(model, outer_call)?;
        let mut path_names = vec![None; count];
        let mut generic_bases = vec![None; count];
        assign_uncollided(&by_terminal, &mut taken, &mut path_names, &mut generic_bases)?;
        assign_collided(&by_terminal, &mut taken, &mut path_names, &mut generic_bases)?;
        let mut base_names = path_names;
        resolve_generics(model, &generic_bases, &mut taken, &mut base_names)?;
        assign_pathless_compounds(model, outer_call, &mut taken, &mut base_names)?;
        Ok(Self { base_names, taken })
    }

    /// Returns the base `PascalCase` name for canonical `id`, if one was assigned.
    pub(crate) fn base_name(&self, model: &Model<'_>, id: TypeId) -> Option<&str> {
        let canonical = model.canonical_id(id);
        let index = cast::widen_u32_to_usize(model.type_index(canonical)?);
        self.base_names.get(index).and_then(Option::as_deref)
    }

    /// Reserves a fresh suffixed name (e.g. `<base>View` or `<base>Decoded`) guaranteed not to
    /// collide with any existing identifier in `crate::types`.
    pub(crate) fn claim_suffixed(&mut self, base: &str, suffix: &str) -> String {
        let candidate =
            if base.ends_with(suffix) { String::from(base) } else { format!("{base}{suffix}") };
        if self.taken.insert(candidate.clone()) {
            return candidate;
        }
        let mut counter: usize = 2;
        // Bound: strictly increasing `counter` reaches an unused identifier in finite steps.
        loop {
            let numbered = format!("{candidate}{counter}");
            if self.taken.insert(numbered.clone()) {
                return numbered;
            }
            counter = counter.saturating_add(1);
        }
    }
}

/// Builds the initial set of reserved identifiers in `crate::types`.
fn initial_reserved(builtins: &BTreeSet<Builtin>) -> BTreeSet<String> {
    let mut taken: BTreeSet<String> =
        RESERVED_TYPE_NAMES.iter().map(|&name| String::from(name)).collect();
    for &builtin in builtins {
        let _: bool = taken.insert(String::from(builtin.rust_name()));
    }
    taken
}

/// One unique scale-info path participating in collision-driven qualification.
struct PathGroupEntry<'model, 'metadata> {
    /// Scale-info path segments.
    path: &'model [&'metadata [u8]],
    /// Model indices sharing this path (1 for `Owner`, multiple for generic `Anonymous`).
    indices: Vec<usize>,
    /// Whether this entry owns its path (`true`) or is a generic `Anonymous` group (`false`).
    is_owner: bool,
}

/// Groups non-builtin, non-transparent, non-`Option`/`Result` types by `PascalCase` terminal name.
fn group_paths_by_terminal<'model, 'metadata>(
    model: &'model Model<'metadata>,
    outer_call: TypeId,
) -> Result<BTreeMap<String, Vec<PathGroupEntry<'model, 'metadata>>>, EmitError> {
    let mut by_path: BTreeMap<&'model [&'metadata [u8]], PathGroupEntry<'model, 'metadata>> =
        BTreeMap::new();
    for (index, ty) in model.types.iter().enumerate() {
        let id = ty.source.type_id;
        if id == outer_call || ty.path.is_empty() || ty.fixed_size == Some(0) {
            continue;
        }
        if is_native_or_builtin(model, id) {
            continue;
        }
        let is_owner = match ty.path_ownership {
            PathOwnership::Owner => true,
            PathOwnership::Anonymous => false,
            PathOwnership::Alias => continue,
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
        let last = entry.path.last().ok_or(EmitError::Malformed)?;
        let raw = names::identifier(last, Case::Pascal).map_err(|_err| EmitError::Malformed)?;
        let terminal = rust_emit::rust_pascal_ident(&raw);
        by_terminal.entry(terminal).or_insert(Vec::new()).push(entry);
    }
    Ok(by_terminal)
}

/// Returns whether `id` lowers directly to a builtin or native Rust std/core type.
fn is_native_or_builtin(model: &Model<'_>, id: TypeId) -> bool {
    let is_builtin_or_transparent = schema::match_builtin(model, id).is_some()
        || schema::transparent_container_inner(model, id).is_some();
    let is_option_or_result =
        schema::match_option(model, id).is_some() || schema::match_result(model, id).is_some();
    is_builtin_or_transparent || is_option_or_result
}

/// Assigns verbatim unqualified terminal names to every unique non-reserved path.
fn assign_uncollided(
    by_terminal: &BTreeMap<String, Vec<PathGroupEntry<'_, '_>>>,
    taken: &mut BTreeSet<String>,
    path_names: &mut [Option<String>],
    generic_bases: &mut [Option<String>],
) -> Result<(), EmitError> {
    for (terminal, group) in by_terminal {
        if group.len() == 1
            && let Some(sole) = group.first()
            && !taken.contains(terminal)
        {
            let _: bool = taken.insert(terminal.clone());
            assign_group(sole, terminal, path_names, generic_bases)?;
        }
    }
    Ok(())
}

/// Qualifies every colliding or reserved terminal group using minimal module segments.
fn assign_collided(
    by_terminal: &BTreeMap<String, Vec<PathGroupEntry<'_, '_>>>,
    taken: &mut BTreeSet<String>,
    path_names: &mut [Option<String>],
    generic_bases: &mut [Option<String>],
) -> Result<(), EmitError> {
    for (terminal, group) in by_terminal {
        if group.len() == 1
            && let Some(sole) = group.first()
            && is_assigned(sole, path_names, generic_bases)
        {
            continue;
        }
        qualify_group(terminal, group, taken, path_names, generic_bases)?;
    }
    Ok(())
}

/// Returns whether `entry` already received an assigned name.
fn is_assigned(
    entry: &PathGroupEntry<'_, '_>,
    path_names: &[Option<String>],
    generic_bases: &[Option<String>],
) -> bool {
    let Some(&first) = entry.indices.first() else { return false };
    if entry.is_owner {
        path_names.get(first).and_then(Option::as_ref).is_some()
    } else {
        generic_bases.get(first).and_then(Option::as_ref).is_some()
    }
}

/// Stores `chosen` across every model index in `entry`.
fn assign_group(
    entry: &PathGroupEntry<'_, '_>,
    chosen: &str,
    path_names: &mut [Option<String>],
    generic_bases: &mut [Option<String>],
) -> Result<(), EmitError> {
    let target = if entry.is_owner { path_names } else { generic_bases };
    for &index in &entry.indices {
        *target.get_mut(index).ok_or(EmitError::Malformed)? = Some(String::from(chosen));
    }
    Ok(())
}

/// Per-entry qualification ladder for one colliding terminal group.
struct QualifierProgress {
    /// Preferred qualifiers with boilerplate segments skipped and `pallet_`/`frame_` stripped.
    preferred: Vec<String>,
    /// Raw qualifiers retaining all path segments.
    raw: Vec<String>,
    /// Active qualifier count.
    depth: usize,
    /// Whether this entry has escalated from `preferred` to `raw`.
    escalated: bool,
}

impl QualifierProgress {
    /// Builds the candidate `PascalCase` name at the current qualification depth.
    fn candidate(&self, terminal: &str) -> String {
        let list = if self.escalated { &self.raw } else { &self.preferred };
        let start = list.len().saturating_sub(self.depth);
        let mut combined = String::new();
        if let Some(selected) = list.get(start..) {
            for segment in selected {
                combined.push_str(segment);
            }
        }
        combined.push_str(terminal);
        rust_emit::rust_pascal_ident(&names::dedup_pascal(&combined))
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

/// Qualifies every colliding path in `group` until all names are distinct and unreserved.
fn qualify_group(
    terminal: &str,
    group: &[PathGroupEntry<'_, '_>],
    taken: &mut BTreeSet<String>,
    path_names: &mut [Option<String>],
    generic_bases: &mut [Option<String>],
) -> Result<(), EmitError> {
    let mut progress = Vec::with_capacity(group.len());
    for entry in group {
        let (_, modules) = entry.path.split_last().ok_or(EmitError::Malformed)?;
        progress.push(QualifierProgress {
            preferred: preferred_qualifiers(modules)?,
            raw: raw_qualifiers(modules)?,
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
            let unchanged = group.len() > 1 && candidate == terminal;
            if duplicate || taken.contains(candidate) || unchanged {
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
        let unique = claim_unique(name, taken);
        assign_group(entry, &unique, path_names, generic_bases)?;
    }
    Ok(())
}

/// Inserts `base` into `taken`, appending a numeric suffix only if already occupied.
fn claim_unique(base: &str, taken: &mut BTreeSet<String>) -> String {
    if taken.insert(String::from(base)) {
        return String::from(base);
    }
    let mut counter: usize = 2;
    // Bound: strictly increasing `counter` terminates at the first unused suffix.
    loop {
        let candidate = format!("{base}{counter}");
        if taken.insert(candidate.clone()) {
            return candidate;
        }
        counter = counter.saturating_add(1);
    }
}

/// Builds preferred `PascalCase` qualifiers skipping boilerplate segments and `pallet_`/`frame_`.
fn preferred_qualifiers(modules: &[&[u8]]) -> Result<Vec<String>, EmitError> {
    let mut output = Vec::new();
    for &segment in modules {
        let snake = names::identifier(segment, Case::Snake).map_err(|_err| EmitError::Malformed)?;
        if BOILERPLATE_SEGMENTS.contains(&snake.as_str()) {
            continue;
        }
        let trimmed = strip_crate_prefix(&snake);
        let pascal = names::identifier(trimmed.as_bytes(), Case::Pascal)
            .map_err(|_err| EmitError::Malformed)?;
        output.push(pascal);
    }
    Ok(output)
}

/// Builds raw `PascalCase` qualifiers keeping every path segment.
fn raw_qualifiers(modules: &[&[u8]]) -> Result<Vec<String>, EmitError> {
    let mut output = Vec::with_capacity(modules.len());
    for &segment in modules {
        output.push(names::identifier(segment, Case::Pascal).map_err(|_err| EmitError::Malformed)?);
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

/// Resolves monomorphized names for `Anonymous` generic groups sharing one scale-info path.
fn resolve_generics(
    model: &Model<'_>,
    generic_bases: &[Option<String>],
    taken: &mut BTreeSet<String>,
    base_names: &mut [Option<String>],
) -> Result<(), EmitError> {
    let mut groups: BTreeMap<&[&[u8]], Vec<usize>> = BTreeMap::new();
    for (index, ty) in model.types.iter().enumerate() {
        if generic_bases.get(index).and_then(Option::as_ref).is_some() {
            groups.entry(&ty.path).or_insert(Vec::new()).push(index);
        }
    }
    for members in groups.into_values() {
        name_generic_group(model, &members, generic_bases, taken, base_names)?;
    }
    Ok(())
}

/// Names every monomorphized member of one path-reused generic group.
fn name_generic_group(
    model: &Model<'_>,
    members: &[usize],
    generic_bases: &[Option<String>],
    taken: &mut BTreeSet<String>,
    base_names: &mut [Option<String>],
) -> Result<(), EmitError> {
    let mut field_lists: Vec<Vec<TypeId>> = Vec::with_capacity(members.len());
    for &index in members {
        let ty = model.types.get(index).ok_or(EmitError::Malformed)?;
        field_lists.push(distinguishing_field_types(model, ty)?);
    }
    let differing = differing_positions(&field_lists);
    for (position, &index) in members.iter().enumerate() {
        let base =
            generic_bases.get(index).and_then(Option::as_deref).ok_or(EmitError::Malformed)?;
        let fields = field_lists.get(position).ok_or(EmitError::Malformed)?;
        let mut candidate = String::from(base);
        if let Some(&first_diff) = differing.first()
            && let Some(&field_ty) = fields.get(first_diff)
        {
            let tag = short_type_tag(model, field_ty, base_names, generic_bases, Depth::ROOT)?;
            candidate.push_str(&tag);
        }
        let mut chosen = rust_emit::rust_pascal_ident(&names::dedup_pascal(&candidate));
        if taken.contains(&chosen) {
            append_extra_type_tags(
                model,
                &differing,
                fields,
                base_names,
                generic_bases,
                &mut chosen,
            )?;
            chosen = rust_emit::rust_pascal_ident(&names::dedup_pascal(&chosen));
        }
        let unique = claim_unique(&chosen, taken);
        *base_names.get_mut(index).ok_or(EmitError::Malformed)? = Some(unique);
    }
    Ok(())
}

/// Appends additional distinguishing field type tags to `chosen` after the first tag collides.
fn append_extra_type_tags(
    model: &Model<'_>,
    differing: &[usize],
    fields: &[TypeId],
    base_names: &[Option<String>],
    generic_bases: &[Option<String>],
    chosen: &mut String,
) -> Result<(), EmitError> {
    for &extra in differing.iter().skip(1) {
        let Some(&field_ty) = fields.get(extra) else { continue };
        let tag = short_type_tag(model, field_ty, base_names, generic_bases, Depth::ROOT)?;
        chosen.push_str(&tag);
    }
    Ok(())
}

/// Assigns `Type<index>` names to pathless composites, variants, wide tuples (> 12 items), and
/// directly self-recursive sequences.
fn assign_pathless_compounds(
    model: &Model<'_>,
    outer_call: TypeId,
    taken: &mut BTreeSet<String>,
    base_names: &mut [Option<String>],
) -> Result<(), EmitError> {
    for (index, ty) in model.types.iter().enumerate() {
        let id = ty.source.type_id;
        if id == outer_call || model.canonical_id(id) != id || ty.fixed_size == Some(0) {
            continue;
        }
        if base_names.get(index).and_then(Option::as_ref).is_some()
            || is_native_or_builtin(model, id)
        {
            continue;
        }
        let needs_nominal = match ty.source.type_def {
            TypeDef::Composite(_) | TypeDef::Variant(_) => true,
            TypeDef::Tuple(items) => items.len() > schema::MAX_NATIVE_TUPLE_LEN,
            TypeDef::Sequence(_) => rust_emit::plan::is_bare_recursive_sequence(model, id)?,
            TypeDef::Array { len: _, ty: _ }
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => false,
        };
        if needs_nominal {
            let unique = claim_unique(&format!("Type{index}"), taken);
            *base_names.get_mut(index).ok_or(EmitError::Malformed)? = Some(unique);
        }
    }
    Ok(())
}

/// Collects data-carrying field types of a composite, tuple, or variant for generic
/// disambiguation.
fn distinguishing_field_types(model: &Model<'_>, ty: &Type<'_>) -> Result<Vec<TypeId>, EmitError> {
    let mut output = Vec::new();
    match ty.source.type_def {
        TypeDef::Composite(fields) => {
            for field in &fields {
                let field = field.map_err(|_err| EmitError::Malformed)?;
                if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
                    output.push(field.ty);
                }
            }
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                let item = item.map_err(|_err| EmitError::Malformed)?;
                if model.type_carries_data(item).map_err(|_err| EmitError::Malformed)? {
                    output.push(item);
                }
            }
        }
        TypeDef::Variant(variants) => {
            push_variant_distinguishing_fields(model, &variants, &mut output)?;
        }
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => {}
    }
    Ok(output)
}

/// Appends data-carrying variant field types of `variants` to `output`.
fn push_variant_distinguishing_fields(
    model: &Model<'_>,
    variants: &bittensor_metadata::registry::variant::Variants<'_>,
    output: &mut Vec<TypeId>,
) -> Result<(), EmitError> {
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        for field in &variant.fields {
            let field = field.map_err(|_err| EmitError::Malformed)?;
            if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
                output.push(field.ty);
            }
        }
    }
    Ok(())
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

/// Produces a concise `PascalCase` tag describing `id` for monomorphized generic naming.
fn short_type_tag(
    model: &Model<'_>,
    id: TypeId,
    base_names: &[Option<String>],
    generic_bases: &[Option<String>],
    depth: Depth,
) -> Result<String, EmitError> {
    if schema::is_raw_byte_sequence(model, id)? {
        return Ok(String::from("Bytes"));
    }
    if schema::is_string_type(model, id)? {
        return Ok(String::from("Str"));
    }
    let (unwrapped, _) = schema::unwrap_transparent(model, id)?;
    let canonical = model.canonical_id(unwrapped);
    let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
    if ty.fixed_size == Some(0) {
        return Ok(String::from("Unit"));
    }
    if let Some(builtin) = schema::match_builtin(model, canonical) {
        return Ok(String::from(builtin.rust_name()));
    }
    if let Some(opt) = schema::match_option(model, canonical) {
        let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
        let inner = short_type_tag(model, opt.some_ty, base_names, generic_bases, next)?;
        return Ok(format!("Opt{inner}"));
    }
    if let Some(result_parts) = schema::match_result(model, canonical) {
        let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
        let ok = short_type_tag(model, result_parts.ok_ty, base_names, generic_bases, next)?;
        return Ok(format!("Result{ok}"));
    }
    let index = cast::widen_u32_to_usize(model.type_index(canonical).ok_or(EmitError::Malformed)?);
    if let Some(named) = base_names.get(index).and_then(Option::as_deref) {
        return Ok(String::from(named));
    }
    if let Some(generic) = generic_bases.get(index).and_then(Option::as_deref) {
        return Ok(String::from(generic));
    }
    short_structural_tag(model, ty, index, base_names, generic_bases, depth)
}

/// Produces a concise `PascalCase` tag for an unnamed structural type.
fn short_structural_tag(
    model: &Model<'_>,
    ty: &Type<'_>,
    index: usize,
    base_names: &[Option<String>],
    generic_bases: &[Option<String>],
    depth: Depth,
) -> Result<String, EmitError> {
    let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => {
            Ok(String::from(schema::primitive_short_pascal(primitive)))
        }
        TypeDef::Sequence(elem) => {
            if ty.recursive && depth.level() > 0 {
                return Ok(format!("Seq{index}"));
            }
            let inner = short_type_tag(model, elem, base_names, generic_bases, next)?;
            Ok(format!("Vec{inner}"))
        }
        TypeDef::Array { len, ty: elem } => {
            if schema::is_byte_array(model, elem)? {
                return Ok(format!("Bytes{len}"));
            }
            let inner = short_type_tag(model, elem, base_names, generic_bases, next)?;
            Ok(format!("{inner}Array{len}"))
        }
        TypeDef::Tuple(items) => {
            let mut text = String::from("Tuple");
            for item in &items {
                let item = item.map_err(|_err| EmitError::Malformed)?;
                if model.type_carries_data(item).map_err(|_err| EmitError::Malformed)? {
                    let piece = short_type_tag(model, item, base_names, generic_bases, next)?;
                    text.push_str(&piece);
                }
            }
            Ok(text)
        }
        TypeDef::BitSequence(_) => Ok(String::from("BitSequence")),
        TypeDef::Composite(_) | TypeDef::Variant(_) | TypeDef::Compact(_) => {
            Ok(format!("Type{index}"))
        }
    }
}
