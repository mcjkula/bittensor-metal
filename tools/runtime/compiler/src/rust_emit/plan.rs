//! Complete Rust type, lifetime, trait-derivation, cycle-breaker, and pallet-call plan derived
//! directly from [`Model`].

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::cast;
use crate::model::operation::OperationDefinition;
use crate::model::{Model, Type, analysis};
use crate::names::{self, Case, FieldName};
use crate::rust_emit::naming::TypeNames;
use crate::rust_emit::schema::{self, Builtin, Role};
use crate::rust_emit::{self, EmitError};

/// Lifetime spelling inserted into rendered Rust type expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LifetimeRef {
    /// Explicit `'a` lifetime parameter (inside struct/enum definitions and explicit signatures).
    Named,
    /// Elided `'_` lifetime (inside helper parameter positions like `&RuntimeCall<'_>`).
    Elided,
    /// `'static` lifetime (for constant/custom-value decoders over embedded static bytes).
    Static,
}

impl LifetimeRef {
    /// Returns the Rust lifetime token for `&<lt>` / `<'lt>` contexts.
    pub(crate) const fn token(self) -> &'static str {
        match self {
            Self::Named => "'a",
            Self::Elided => "'_",
            Self::Static => "'static",
        }
    }

    /// Returns the Rust reference prefix (`&'a `, `&`, or `&'static `).
    pub(crate) const fn ref_prefix(self) -> &'static str {
        match self {
            Self::Named => "&'a ",
            Self::Elided => "&",
            Self::Static => "&'static ",
        }
    }
}

/// Position where a Rust type expression appears (governs cycle-breaker borrowing on input).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldPosition {
    /// Direct struct field, enum payload, `Option`/`Result` argument, tuple element, or call arg.
    Field,
    /// Direct element of a `&'a [Elem]` slice (already behind a slice reference).
    SliceElement,
    /// Top-level standalone type expression (e.g. `RuntimeCall<'a>` itself).
    TopLevel,
}

/// Bundled rendering coordinates for recursive type-expression formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExprRender {
    /// Input vs decoded view role.
    role: Role,
    /// Lifetime spelling to insert.
    lifetime: LifetimeRef,
    /// Surrounding syntactic position.
    position: FieldPosition,
}

impl ExprRender {
    /// Returns a copy targeting [`FieldPosition::Field`].
    const fn as_field(self) -> Self {
        Self { role: self.role, lifetime: self.lifetime, position: FieldPosition::Field }
    }
}

/// Assigned suffixed view and recursive decoded type name maps.
struct ViewNameMaps {
    /// Suffixed view type names for canonical types needing a distinct `View` declaration.
    view: BTreeMap<TypeId, String>,
    /// Suffixed decoded enum/struct names for output-reachable recursive composite/variant types.
    decoded: BTreeMap<TypeId, String>,
}

/// One data-carrying field of a pallet call struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CallField {
    /// Escaped Rust field identifier.
    pub name: String,
    /// Original scale-info field type id.
    pub ty: TypeId,
}

const _: () = assert!(size_of::<CallField>() <= 32, "one pallet call field descriptor");

/// One pallet call operation mapped to its generated struct in `calls/<pallet>.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CallSpec {
    /// Wire pallet index.
    pub pallet_index: u8,
    /// Wire call index within the pallet.
    pub call_index: u8,
    /// `PascalCase` struct and pallet-`Call` variant name.
    pub struct_name: String,
    /// Whether the original scale-info variant had named fields (`true`) or unnamed (`false`).
    pub fields_named: bool,
    /// Data-carrying fields in wire order.
    pub fields: Vec<CallField>,
    /// Exact encoded byte length (including the 2-byte prefix) when fixed-size.
    pub fixed_size: Option<usize>,
    /// Whether the generated call struct borrows `'a`.
    pub needs_lifetime: bool,
    /// Whether the generated call struct can derive `Default`.
    pub can_default: bool,
}

const _: () = assert!(size_of::<CallSpec>() <= 80, "one pallet call specification");

/// One pallet present in `calls::RuntimeCall` and emitted under `calls/<pallet>.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PalletCallModule {
    /// Wire pallet index in `model.outer_call`.
    pub pallet_index: u8,
    /// Variant name inside `calls::RuntimeCall` (e.g. `System`, `SubtensorModule`).
    pub variant_name: String,
    /// Module name under `calls/` (e.g. `system`, `subtensor_module`).
    pub module_name: String,
    /// Name of the pallet call enum inside `calls::<module>` (`Call`, or `PalletCall` if a call
    /// itself is named `Call`).
    pub enum_name: String,
    /// Canonical `TypeId` of this pallet's `Call` enum.
    pub call_enum_id: TypeId,
    /// Ordered calls belonging to this pallet.
    pub calls: Vec<CallSpec>,
    /// Whether `calls::<module>::<enum_name>` borrows `'a`.
    pub enum_needs_lifetime: bool,
}

const _: () = assert!(size_of::<PalletCallModule>() <= 112, "one pallet call module");

/// Pallet call module table and enum-id lookup index.
struct PalletCallTable {
    /// Ordered pallet call modules.
    modules: Vec<PalletCallModule>,
    /// Lookup from canonical pallet `Call` enum `TypeId` -> index into `modules`.
    by_enum: BTreeMap<TypeId, usize>,
}

/// Precomputed reachability and cycle-breaker tables used while assigning view/decoded names.
struct ViewNamingInputs<'tables> {
    /// Canonical `TypeId` of `model.outer_call`.
    outer_call: TypeId,
    /// Per-model-index input reachability.
    input_reach: &'tables [bool],
    /// Per-model-index output reachability.
    output_reach: &'tables [bool],
    /// Per-model-index flag indicating View differs structurally from Input.
    distinct_view: &'tables [bool],
    /// Canonical recursive `TypeId`s wrapped as opaque `&'a [u8]` views.
    view_wrappers: &'tables BTreeSet<TypeId>,
    /// Canonical bare self-recursive `Sequence` types.
    bare_recursive_sequences: &'tables BTreeSet<TypeId>,
}

/// Complete lowered plan consumed by every `rust_emit` module.
#[derive(Debug)]
pub(crate) struct Plan {
    /// Builtin types present in the model.
    builtins: BTreeSet<Builtin>,
    /// Canonical `TypeId` of `model.outer_call`.
    outer_call: TypeId,
    /// Per-model-index flag: reachable from any operation input or `outer_call`.
    input_reach: Vec<bool>,
    /// Per-model-index flag: reachable from any decoded output.
    output_reach: Vec<bool>,
    /// Canonical recursive `TypeId`s broken with `&'a T<'a>` in `Role::Input` fields.
    pointer_targets: BTreeSet<TypeId>,
    /// Canonical recursive `TypeId`s wrapped as opaque `&'a [u8]` + `Depth` views with `.decode()`.
    view_wrappers: BTreeSet<TypeId>,
    /// Canonical bare self-recursive `TypeDef::Sequence` types needing a newtype struct.
    bare_recursive_sequences: BTreeSet<TypeId>,
    /// Per-model-index flag: `Role::Input` Rust type borrows `'a`.
    input_lifetime: Vec<bool>,
    /// Per-model-index flag: `Role::View` Rust type borrows `'a`.
    view_lifetime: Vec<bool>,
    /// Per-model-index flag: `Role::Input` Rust type implements `Default`.
    input_default: Vec<bool>,
    /// Per-model-index flag: `Role::View` Rust type implements `Default`.
    view_default: Vec<bool>,
    /// Resolved verbatim collision-driven base names.
    names: TypeNames,
    /// Suffixed view type names for canonical types needing a distinct `View` declaration.
    view_names: BTreeMap<TypeId, String>,
    /// Suffixed decoded enum/struct names for output-reachable recursive composite/variant types.
    decoded_names: BTreeMap<TypeId, String>,
    /// Ordered pallet call modules derived from `model.outer_call` and call operations.
    pallets: Vec<PalletCallModule>,
    /// Lookup from canonical pallet `Call` enum `TypeId` -> index into [`Self::pallets`].
    pallet_by_call_enum: BTreeMap<TypeId, usize>,
}

impl Plan {
    /// Builds the complete Rust emission plan directly from `model`.
    pub(crate) fn build(model: &Model<'_>) -> Result<Self, EmitError> {
        let outer_call = model.canonical_id(model.outer_call);
        let builtins = collect_builtins(model);
        let input_reach = compute_input_reach(model)?;
        let output_reach = compute_output_reach(model)?;
        let distinct_view = compute_distinct_view(model)?;
        let pointer_targets = compute_pointer_targets(model, outer_call)?;
        let bare_recursive_sequences = compute_bare_recursive_sequences(model)?;
        let mut view_wrappers = pointer_targets.clone();
        for &seq_id in &bare_recursive_sequences {
            let _: bool = view_wrappers.insert(seq_id);
        }
        let input_lifetime = compute_lifetimes(model, Role::Input, &pointer_targets)?;
        let view_lifetime = compute_lifetimes(model, Role::View, &view_wrappers)?;
        let input_default = compute_defaults(model, Role::Input, &pointer_targets, &view_wrappers)?;
        let view_default = compute_defaults(model, Role::View, &pointer_targets, &view_wrappers)?;
        let mut names = TypeNames::build(model, &builtins, outer_call)?;
        let naming_inputs = ViewNamingInputs {
            outer_call,
            input_reach: &input_reach,
            output_reach: &output_reach,
            distinct_view: &distinct_view,
            view_wrappers: &view_wrappers,
            bare_recursive_sequences: &bare_recursive_sequences,
        };
        let view_maps = assign_view_and_decoded_names(model, &naming_inputs, &mut names)?;
        let pallet_table = build_pallet_calls(
            model,
            outer_call,
            &input_lifetime,
            &input_default,
            &pointer_targets,
        )?;
        Ok(Self {
            builtins,
            outer_call,
            input_reach,
            output_reach,
            pointer_targets,
            view_wrappers,
            bare_recursive_sequences,
            input_lifetime,
            view_lifetime,
            input_default,
            view_default,
            names,
            view_names: view_maps.view,
            decoded_names: view_maps.decoded,
            pallets: pallet_table.modules,
            pallet_by_call_enum: pallet_table.by_enum,
        })
    }

    /// Returns the builtin types present in the model.
    pub(crate) const fn builtins(&self) -> &BTreeSet<Builtin> {
        &self.builtins
    }

    /// Returns the canonical `TypeId` of `model.outer_call`.
    pub(crate) const fn outer_call(&self) -> TypeId {
        self.outer_call
    }

    /// Returns the ordered pallet call modules.
    pub(crate) fn pallets(&self) -> &[PalletCallModule] {
        &self.pallets
    }

    /// Returns whether canonical `id` is wrapped in an opaque recursive view (`as_bytes`/`decode`).
    pub(crate) fn is_view_wrapper(&self, model: &Model<'_>, id: TypeId) -> bool {
        self.view_wrappers.contains(&model.canonical_id(id))
    }

    /// Returns whether canonical `id` is a bare self-recursive `Sequence` newtype.
    pub(crate) fn is_bare_recursive_seq(&self, model: &Model<'_>, id: TypeId) -> bool {
        self.bare_recursive_sequences.contains(&model.canonical_id(id))
    }

    /// Returns whether canonical `id` is reachable from inputs.
    pub(crate) fn is_input_reachable(&self, model: &Model<'_>, id: TypeId) -> bool {
        flag_at(&self.input_reach, model, id)
    }

    /// Returns whether canonical `id` is reachable from decoded outputs.
    pub(crate) fn is_output_reachable(&self, model: &Model<'_>, id: TypeId) -> bool {
        flag_at(&self.output_reach, model, id)
    }

    /// Returns whether `id` borrows `'a` in `role`.
    pub(crate) fn needs_lifetime(&self, model: &Model<'_>, id: TypeId, role: Role) -> bool {
        let table = match role {
            Role::Input => &self.input_lifetime,
            Role::View => &self.view_lifetime,
        };
        flag_at(table, model, id)
    }

    /// Returns whether `id` implements `Default` in `role`.
    pub(crate) fn implements_default(&self, model: &Model<'_>, id: TypeId, role: Role) -> bool {
        let table = match role {
            Role::Input => &self.input_default,
            Role::View => &self.view_default,
        };
        flag_at(table, model, id)
    }

    /// Returns the base `PascalCase` name of canonical `id`, if nominal.
    pub(crate) fn base_name(&self, model: &Model<'_>, id: TypeId) -> Option<&str> {
        let canonical = model.canonical_id(id);
        if canonical == self.outer_call {
            return Some("RuntimeCall");
        }
        self.names.base_name(model, canonical)
    }

    /// Returns the distinct view type name of canonical `id`, when emitted as a separate view type.
    pub(crate) fn view_name(&self, model: &Model<'_>, id: TypeId) -> Option<&str> {
        let canonical = model.canonical_id(id);
        self.view_names.get(&canonical).map(String::as_str)
    }

    /// Returns the one-layer decoded type name for an output-reachable recursive type `id`.
    pub(crate) fn decoded_name(&self, model: &Model<'_>, id: TypeId) -> Option<&str> {
        let canonical = model.canonical_id(id);
        self.decoded_names.get(&canonical).map(String::as_str)
    }

    /// Returns the [`PalletCallModule`] owning canonical pallet `Call` enum `id`, if any.
    pub(crate) fn pallet_for_call_enum(
        &self,
        model: &Model<'_>,
        id: TypeId,
    ) -> Option<&PalletCallModule> {
        let canonical = model.canonical_id(id);
        let &slot = self.pallet_by_call_enum.get(&canonical)?;
        self.pallets.get(slot)
    }

    /// Returns the module-qualified Rust type path (without lifetime arguments) for a nominal type
    /// `id` in `role`.
    pub(crate) fn nominal_path(
        &self,
        model: &Model<'_>,
        id: TypeId,
        role: Role,
    ) -> Result<String, EmitError> {
        let canonical = model.canonical_id(id);
        if let Some(builtin) = schema::match_builtin(model, canonical) {
            return Ok(format!("crate::types::{}", builtin.rust_name()));
        }
        if role == Role::View
            && let Some(view) = self.view_names.get(&canonical)
        {
            return Ok(format!("crate::types::{view}"));
        }
        if canonical == self.outer_call {
            return Ok(String::from("crate::calls::RuntimeCall"));
        }
        if let Some(pallet) = self.pallet_for_call_enum(model, canonical) {
            return Ok(format!("crate::calls::{}::{}", pallet.module_name, pallet.enum_name));
        }
        let name = self.base_name(model, canonical).ok_or(EmitError::Malformed)?;
        Ok(format!("crate::types::{name}"))
    }

    /// Renders the complete Rust type expression for `id` in `role`, using `lifetime` and
    /// `position`.
    pub(crate) fn type_expr(
        &self,
        model: &Model<'_>,
        id: TypeId,
        role: Role,
        lifetime: LifetimeRef,
        position: FieldPosition,
    ) -> Result<String, EmitError> {
        self.type_expr_at(model, id, ExprRender { role, lifetime, position }, Depth::ROOT)
    }

    /// Returns whether `field_ty` in `Role::Input` is passed via a cycle-breaking `&'a T` field.
    pub(crate) fn is_borrowed_pointer_field(&self, model: &Model<'_>, field_ty: TypeId) -> bool {
        let Ok(false) = schema::is_raw_byte_sequence(model, field_ty) else { return false };
        let Ok(false) = schema::is_string_type(model, field_ty) else { return false };
        let Ok((unwrapped, _)) = schema::unwrap_transparent(model, field_ty) else { return false };
        let canonical = model.canonical_id(unwrapped);
        self.pointer_targets.contains(&canonical)
    }

    /// Returns whether `id` needs a nominal declaration in `crate::types` for `role`.
    pub(crate) fn emits_nominal_in_types(&self, model: &Model<'_>, id: TypeId, role: Role) -> bool {
        let canonical = model.canonical_id(id);
        if canonical != id {
            return false;
        }
        let Some(ty) = model.type_by_id(canonical) else { return false };
        if ty.fixed_size == Some(0) || schema::match_builtin(model, canonical).is_some() {
            return false;
        }
        if schema::transparent_inner(model, canonical).is_some()
            || schema::match_option(model, canonical).is_some()
            || schema::match_result(model, canonical).is_some()
        {
            return false;
        }
        let is_compound = matches!(ty.source.type_def, TypeDef::Composite(_) | TypeDef::Variant(_))
            || matches!(
                ty.source.type_def,
                TypeDef::Tuple(items) if items.len() > schema::MAX_NATIVE_TUPLE_LEN
            )
            || self.bare_recursive_sequences.contains(&canonical);
        if !is_compound {
            return false;
        }
        match role {
            Role::Input => {
                if canonical == self.outer_call || self.pallet_by_call_enum.contains_key(&canonical)
                {
                    return false;
                }
                self.is_input_reachable(model, canonical)
                    || (self.is_output_reachable(model, canonical)
                        && !self.view_names.contains_key(&canonical))
            }
            Role::View => {
                self.is_output_reachable(model, canonical)
                    && self.view_names.contains_key(&canonical)
            }
        }
    }

    /// Recursive worker for [`Self::type_expr`].
    fn type_expr_at(
        &self,
        model: &Model<'_>,
        id: TypeId,
        render: ExprRender,
        depth: Depth,
    ) -> Result<String, EmitError> {
        if schema::is_raw_byte_sequence(model, id)? {
            return Ok(format!("{}[u8]", render.lifetime.ref_prefix()));
        }
        if schema::is_string_type(model, id)? {
            return Ok(format!("{}str", render.lifetime.ref_prefix()));
        }
        let (unwrapped, _) = schema::unwrap_transparent(model, id)?;
        let canonical = model.canonical_id(unwrapped);
        let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
        if ty.fixed_size == Some(0) {
            return Ok(String::from("()"));
        }
        if let Some(builtin) = schema::match_builtin(model, canonical) {
            return Ok(format!("crate::types::{}", builtin.rust_name()));
        }
        let field_render = render.as_field();
        if let Some(opt) = schema::match_option(model, canonical) {
            let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
            let inner = self.type_expr_at(model, opt.some_ty, field_render, next)?;
            return Ok(format!("Option<{inner}>"));
        }
        if let Some(result_parts) = schema::match_result(model, canonical) {
            let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
            let ok = self.type_expr_at(model, result_parts.ok_ty, field_render, next)?;
            let err_ty = self.type_expr_at(model, result_parts.err_ty, field_render, next)?;
            return Ok(format!("Result<{ok}, {err_ty}>"));
        }
        self.compound_type_expr(model, canonical, ty, render, depth)
    }

    /// Renders compound/primitive/nominal Rust type expressions.
    fn compound_type_expr(
        &self,
        model: &Model<'_>,
        canonical: TypeId,
        ty: &Type<'_>,
        render: ExprRender,
        depth: Depth,
    ) -> Result<String, EmitError> {
        let lt = render.lifetime.token();
        match ty.source.type_def {
            TypeDef::Primitive(Primitive::Str) => {
                Ok(format!("{}str", render.lifetime.ref_prefix()))
            }
            TypeDef::Primitive(primitive) => {
                Ok(String::from(schema::primitive_rust_type(primitive, lt)))
            }
            TypeDef::BitSequence(_) => Ok(format!("crate::cursor::BitSequence<{lt}>")),
            TypeDef::Sequence(elem) => {
                if self.bare_recursive_sequences.contains(&canonical) {
                    return self.nominal_with_lt(model, canonical, render);
                }
                let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
                match render.role {
                    Role::Input => {
                        let elem_render = ExprRender {
                            role: Role::Input,
                            lifetime: render.lifetime,
                            position: FieldPosition::SliceElement,
                        };
                        let item = self.type_expr_at(model, elem, elem_render, next)?;
                        Ok(format!("{}[{item}]", render.lifetime.ref_prefix()))
                    }
                    Role::View => {
                        let elem_render = ExprRender {
                            role: Role::View,
                            lifetime: render.lifetime,
                            position: FieldPosition::Field,
                        };
                        let item = self.type_expr_at(model, elem, elem_render, next)?;
                        Ok(format!("crate::cursor::Cursor<{lt}, {item}>"))
                    }
                }
            }
            TypeDef::Array { len: 0, ty: _ } => Ok(String::from("()")),
            TypeDef::Array { len, ty: elem } => {
                if schema::is_byte_array(model, elem)? {
                    return Ok(format!("[u8; {len}]"));
                }
                let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
                let field_render = render.as_field();
                if render.role == Role::View && schema::is_array_cursor(model, len, elem)? {
                    let item = self.type_expr_at(model, elem, field_render, next)?;
                    return Ok(format!("crate::cursor::Cursor<{lt}, {item}>"));
                }
                let item = self.type_expr_at(model, elem, field_render, next)?;
                Ok(format!("[{item}; {len}]"))
            }
            TypeDef::Tuple(items) => {
                if items.len() > schema::MAX_NATIVE_TUPLE_LEN {
                    return self.nominal_with_lt(model, canonical, render);
                }
                self.tuple_type_expr(model, &items, render, depth)
            }
            TypeDef::Composite(_) | TypeDef::Variant(_) => {
                self.nominal_with_lt(model, canonical, render)
            }
            TypeDef::Compact(_) => Err(EmitError::Malformed),
        }
    }

    /// Renders a native Rust tuple type expression `(T0, T1, ...)`.
    fn tuple_type_expr(
        &self,
        model: &Model<'_>,
        items: &bittensor_metadata::registry::TypeIds<'_>,
        render: ExprRender,
        depth: Depth,
    ) -> Result<String, EmitError> {
        let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
        let field_render = render.as_field();
        let mut parts = Vec::new();
        for item in items {
            let item = item.map_err(|_err| EmitError::Malformed)?;
            parts.push(self.type_expr_at(model, item, field_render, next)?);
        }
        match parts.as_slice() {
            [] => Ok(String::from("()")),
            [only] => Ok(format!("({only},)")),
            many => Ok(format!("({})", many.join(", "))),
        }
    }

    /// Renders a nominal struct/enum type path with optional `<lt>` and cycle-breaker `&<lt>`.
    fn nominal_with_lt(
        &self,
        model: &Model<'_>,
        canonical: TypeId,
        render: ExprRender,
    ) -> Result<String, EmitError> {
        let base = self.nominal_path(model, canonical, render.role)?;
        let with_lt = if self.needs_lifetime(model, canonical, render.role) {
            format!("{base}<{}>", render.lifetime.token())
        } else {
            base
        };
        if render.role == Role::Input
            && render.position == FieldPosition::Field
            && self.pointer_targets.contains(&canonical)
        {
            Ok(format!("{}{with_lt}", render.lifetime.ref_prefix()))
        } else {
            Ok(with_lt)
        }
    }
}

/// Reads a boolean flag for canonical `id` from a model-indexed table.
fn flag_at(table: &[bool], model: &Model<'_>, id: TypeId) -> bool {
    let canonical = model.canonical_id(id);
    match model.type_index(canonical) {
        Some(index) => table.get(cast::widen_u32_to_usize(index)).copied().unwrap_or(false),
        None => false,
    }
}

/// Collects all [`Builtin`] types present in `model`.
fn collect_builtins(model: &Model<'_>) -> BTreeSet<Builtin> {
    let mut set = BTreeSet::new();
    for ty in &model.types {
        if let Some(builtin) = schema::match_builtin(model, ty.source.type_id) {
            let _: bool = set.insert(builtin);
        }
    }
    set
}

/// Computes canonical model types reachable from any operation input or `model.outer_call`.
fn compute_input_reach(model: &Model<'_>) -> Result<Vec<bool>, EmitError> {
    let mut seeds = Vec::new();
    if model.type_index(model.outer_call).is_some() {
        seeds.push(model.outer_call);
    }
    for ty in &model.types {
        if ty.reachable_from_input {
            seeds.push(ty.source.type_id);
        }
    }
    propagate_reach(model, seeds)
}

/// Computes canonical model types reachable from any operation decoded output.
fn compute_output_reach(model: &Model<'_>) -> Result<Vec<bool>, EmitError> {
    let mut seeds = Vec::new();
    for operation in &model.operations {
        if let Some(output) = operation.output() {
            seeds.push(output);
        }
    }
    propagate_reach(model, seeds)
}

/// Expands `seeds` over canonical type children into a model-indexed reachability vector.
fn propagate_reach(model: &Model<'_>, mut pending: Vec<TypeId>) -> Result<Vec<bool>, EmitError> {
    let mut reached = vec![false; model.types.len()];
    let mut children = Vec::new();
    // Bound: each canonical model type enters `reached` at most once.
    while let Some(id) = pending.pop() {
        let canonical = model.canonical_id(id);
        let index =
            cast::widen_u32_to_usize(model.type_index(canonical).ok_or(EmitError::Malformed)?);
        let slot = reached.get_mut(index).ok_or(EmitError::Malformed)?;
        if *slot {
            continue;
        }
        *slot = true;
        let ty = model.types.get(index).ok_or(EmitError::Malformed)?;
        children.clear();
        analysis::definition_children(&ty.source.type_def, &mut children)
            .map_err(|_err| EmitError::Malformed)?;
        for &child in &children {
            pending.push(child);
        }
    }
    Ok(reached)
}

/// Computes which model types have a distinct `Role::View` Rust type compared to `Role::Input`.
fn compute_distinct_view(model: &Model<'_>) -> Result<Vec<bool>, EmitError> {
    let mut distinct = vec![false; model.types.len()];
    for (index, ty) in model.types.iter().enumerate() {
        if is_directly_distinct_view(model, ty)? {
            *distinct.get_mut(index).ok_or(EmitError::Malformed)? = true;
        }
    }
    let mut changed = true;
    let mut children = Vec::new();
    // Bound: each pass setting `changed` flips at least one flag from false to true.
    while changed {
        changed = false;
        for (index, ty) in model.types.iter().enumerate() {
            if *distinct.get(index).unwrap_or(&false)
                || schema::match_builtin(model, ty.source.type_id).is_some()
                || schema::is_raw_byte_sequence(model, ty.source.type_id)?
            {
                continue;
            }
            children.clear();
            analysis::definition_children(&ty.source.type_def, &mut children)
                .map_err(|_err| EmitError::Malformed)?;
            if any_child_flag(model, &children, &distinct)? {
                *distinct.get_mut(index).ok_or(EmitError::Malformed)? = true;
                changed = true;
            }
        }
    }
    Ok(distinct)
}

/// Returns whether `ty` itself differs between Input (`&[T]` / `&R`) and View (`Cursor` / `RView`).
fn is_directly_distinct_view(model: &Model<'_>, ty: &Type<'_>) -> Result<bool, EmitError> {
    let id = ty.source.type_id;
    if schema::match_builtin(model, id).is_some()
        || schema::is_raw_byte_sequence(model, id)?
        || schema::is_string_type(model, id)?
    {
        return Ok(false);
    }
    if ty.recursive {
        return Ok(true);
    }
    match ty.source.type_def {
        TypeDef::Sequence(_) => Ok(true),
        TypeDef::Array { len, ty: elem } => schema::is_array_cursor(model, len, elem),
        TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Ok(false),
    }
}

/// Computes the minimal set of canonical recursive `TypeId`s broken with `&'a T<'a>` in
/// `Role::Input` fields so no by-value Rust type recursion exists.
fn compute_pointer_targets(
    model: &Model<'_>,
    outer_call: TypeId,
) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut targets = BTreeSet::new();
    if model.type_by_id(outer_call).is_some_and(|ty| ty.recursive) {
        let _: bool = targets.insert(outer_call);
    }
    let edges = build_value_edges(model)?;
    // Bound: each iteration inserts one previously absent canonical `TypeId` from `edges`.
    while let Some(breaker) = find_cycle_breaker(&edges, &targets) {
        let _: bool = targets.insert(breaker);
    }
    Ok(targets)
}

/// Collects direct by-value child edges among recursive canonical types (excluding sequences,
/// which already break cycles via `&'a [Elem]`).
fn build_value_edges(model: &Model<'_>) -> Result<BTreeMap<TypeId, Vec<TypeId>>, EmitError> {
    let mut edges: BTreeMap<TypeId, Vec<TypeId>> = BTreeMap::new();
    for ty in &model.types {
        if !ty.recursive {
            continue;
        }
        let canonical = model.canonical_id(ty.source.type_id);
        let non_nominal =
            canonical != ty.source.type_id || schema::match_builtin(model, canonical).is_some();
        let skipped = schema::transparent_inner(model, canonical).is_some()
            || schema::is_raw_byte_sequence(model, canonical)?;
        if non_nominal || skipped {
            continue;
        }
        let mut children = Vec::new();
        collect_by_value_children(model, ty, &mut children)?;
        let _: Option<Vec<TypeId>> = edges.insert(canonical, children);
    }
    Ok(edges)
}

/// Collects direct by-value recursive targets referenced by `ty` (skipping `Sequence` edges).
fn collect_by_value_children(
    model: &Model<'_>,
    ty: &Type<'_>,
    output: &mut Vec<TypeId>,
) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Composite(fields) => {
            for field in &fields {
                let field = field.map_err(|_err| EmitError::Malformed)?;
                push_value_target(model, field.ty, Depth::ROOT, output)?;
            }
        }
        TypeDef::Variant(variants) => {
            for variant in &variants {
                let variant = variant.map_err(|_err| EmitError::Malformed)?;
                for field in &variant.fields {
                    let field = field.map_err(|_err| EmitError::Malformed)?;
                    push_value_target(model, field.ty, Depth::ROOT, output)?;
                }
            }
        }
        TypeDef::Tuple(items) => {
            for item in &items {
                let item = item.map_err(|_err| EmitError::Malformed)?;
                push_value_target(model, item, Depth::ROOT, output)?;
            }
        }
        TypeDef::Array { len, ty: elem } if len > 0 => {
            push_value_target(model, elem, Depth::ROOT, output)?;
        }
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => {}
    }
    Ok(())
}

/// Appends the unwrapped canonical target(s) held by value by `child` (descending through
/// `Option` and `Result` because those hold their payload inline by value).
fn push_value_target(
    model: &Model<'_>,
    child: TypeId,
    depth: Depth,
    output: &mut Vec<TypeId>,
) -> Result<(), EmitError> {
    if !model.type_carries_data(child).map_err(|_err| EmitError::Malformed)? {
        return Ok(());
    }
    if schema::is_raw_byte_sequence(model, child)? || schema::is_string_type(model, child)? {
        return Ok(());
    }
    let (unwrapped, _) = schema::unwrap_transparent(model, child)?;
    let canonical = model.canonical_id(unwrapped);
    let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
    if !ty.recursive || matches!(ty.source.type_def, TypeDef::Sequence(_)) {
        return Ok(());
    }
    if let Some(opt) = schema::match_option(model, canonical) {
        let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
        return push_value_target(model, opt.some_ty, next, output);
    }
    if let Some(result_parts) = schema::match_result(model, canonical) {
        let next = depth.descend().map_err(|_err| EmitError::Malformed)?;
        push_value_target(model, result_parts.ok_ty, next, output)?;
        return push_value_target(model, result_parts.err_ty, next, output);
    }
    output.push(canonical);
    Ok(())
}

/// Finds one node still participating in a by-value cycle after removing `targets`.
fn find_cycle_breaker(
    edges: &BTreeMap<TypeId, Vec<TypeId>>,
    targets: &BTreeSet<TypeId>,
) -> Option<TypeId> {
    let mut visited = BTreeSet::new();
    let mut on_stack = BTreeSet::new();
    for &start in edges.keys() {
        if targets.contains(&start) || visited.contains(&start) {
            continue;
        }
        if let Some(cycle_node) = dfs_cycle_from(start, edges, targets, &mut visited, &mut on_stack)
        {
            return Some(cycle_node);
        }
    }
    None
}

/// Runs iterative DFS from `start` returning the first back-edge target outside `targets`.
fn dfs_cycle_from(
    start: TypeId,
    edges: &BTreeMap<TypeId, Vec<TypeId>>,
    targets: &BTreeSet<TypeId>,
    visited: &mut BTreeSet<TypeId>,
    on_stack: &mut BTreeSet<TypeId>,
) -> Option<TypeId> {
    let mut stack: Vec<(TypeId, usize)> = vec![(start, 0)];
    let _: bool = on_stack.insert(start);
    // Bound: each edge in `edges` is inspected at most once per DFS.
    while let Some((node, position)) = stack.last_mut() {
        let current = *node;
        let next_edge = edges.get(&current).and_then(|list| list.get(*position)).copied();
        let Some(neighbor) = next_edge else {
            let _: bool = on_stack.remove(&current);
            let _: bool = visited.insert(current);
            let _ = stack.pop();
            continue;
        };
        *position = position.saturating_add(1);
        if targets.contains(&neighbor) {
            continue;
        }
        if on_stack.contains(&neighbor) {
            return Some(neighbor);
        }
        if !visited.contains(&neighbor) {
            let _: bool = on_stack.insert(neighbor);
            stack.push((neighbor, 0));
        }
    }
    None
}

/// Returns whether `id` is a `TypeDef::Sequence` that reaches itself through ONLY structural
/// wrappers (`Sequence`, `Array`, `Tuple`, `Option`, `Result`, transparent containers) without
/// passing through any nominal `Composite` or `Variant`.
pub(crate) fn is_bare_recursive_sequence(model: &Model<'_>, id: TypeId) -> Result<bool, EmitError> {
    let canonical = model.canonical_id(id);
    let ty = model.type_by_id(canonical).ok_or(EmitError::Malformed)?;
    if !ty.recursive || !matches!(ty.source.type_def, TypeDef::Sequence(_)) {
        return Ok(false);
    }
    let TypeDef::Sequence(first_elem) = ty.source.type_def else { return Ok(false) };
    let mut visited = BTreeSet::new();
    let mut pending = vec![first_elem];
    // Bound: each model `TypeId` enters `visited` at most once.
    while let Some(current) = pending.pop() {
        let current_canonical = model.canonical_id(current);
        if current_canonical == canonical {
            return Ok(true);
        }
        if !visited.insert(current_canonical) {
            continue;
        }
        let current_ty = model.type_by_id(current_canonical).ok_or(EmitError::Malformed)?;
        if let Some(inner) = schema::transparent_inner(model, current_canonical) {
            pending.push(inner);
            continue;
        }
        if let Some(opt) = schema::match_option(model, current_canonical) {
            pending.push(opt.some_ty);
            continue;
        }
        if let Some(result_parts) = schema::match_result(model, current_canonical) {
            pending.push(result_parts.ok_ty);
            pending.push(result_parts.err_ty);
            continue;
        }
        match current_ty.source.type_def {
            TypeDef::Sequence(elem) | TypeDef::Array { len: _, ty: elem } => pending.push(elem),
            TypeDef::Tuple(items) => {
                for item in &items {
                    pending.push(item.map_err(|_err| EmitError::Malformed)?);
                }
            }
            TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {}
        }
    }
    Ok(false)
}

/// Collects all canonical bare self-recursive `Sequence` types in `model`.
fn compute_bare_recursive_sequences(model: &Model<'_>) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut set = BTreeSet::new();
    for ty in &model.types {
        let id = ty.source.type_id;
        if model.canonical_id(id) == id && is_bare_recursive_sequence(model, id)? {
            let _: bool = set.insert(id);
        }
    }
    Ok(set)
}

/// Computes via fixed-point iteration whether each model type borrows `'a` in `role`.
fn compute_lifetimes(
    model: &Model<'_>,
    role: Role,
    breakers: &BTreeSet<TypeId>,
) -> Result<Vec<bool>, EmitError> {
    let mut borrows = vec![false; model.types.len()];
    for (index, ty) in model.types.iter().enumerate() {
        if directly_borrows(model, ty, role, breakers)? {
            *borrows.get_mut(index).ok_or(EmitError::Malformed)? = true;
        }
    }
    let mut changed = true;
    let mut children = Vec::new();
    // Bound: each pass setting `changed` flips at least one flag from false to true.
    while changed {
        changed = false;
        for (index, ty) in model.types.iter().enumerate() {
            if *borrows.get(index).unwrap_or(&false)
                || ty.fixed_size == Some(0)
                || schema::match_builtin(model, ty.source.type_id).is_some()
            {
                continue;
            }
            children.clear();
            analysis::definition_children(&ty.source.type_def, &mut children)
                .map_err(|_err| EmitError::Malformed)?;
            if any_child_flag(model, &children, &borrows)? {
                *borrows.get_mut(index).ok_or(EmitError::Malformed)? = true;
                changed = true;
            }
        }
    }
    Ok(borrows)
}

/// Returns whether `ty` itself directly introduces a `'a` lifetime in `role`.
fn directly_borrows(
    model: &Model<'_>,
    ty: &Type<'_>,
    role: Role,
    breakers: &BTreeSet<TypeId>,
) -> Result<bool, EmitError> {
    let id = ty.source.type_id;
    if ty.fixed_size == Some(0) || schema::match_builtin(model, id).is_some() {
        return Ok(false);
    }
    if breakers.contains(&model.canonical_id(id)) {
        return Ok(true);
    }
    match ty.source.type_def {
        TypeDef::Primitive(Primitive::Str) | TypeDef::Sequence(_) | TypeDef::BitSequence(_) => {
            Ok(true)
        }
        TypeDef::Array { len, ty: elem } => {
            if role == Role::View && schema::is_array_cursor(model, len, elem)? {
                Ok(true)
            } else {
                Ok(false)
            }
        }
        TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_) => Ok(false),
    }
}

/// Computes via fixed-point iteration whether each model type implements `Default` in `role`.
fn compute_defaults(
    model: &Model<'_>,
    role: Role,
    pointer_targets: &BTreeSet<TypeId>,
    view_wrappers: &BTreeSet<TypeId>,
) -> Result<Vec<bool>, EmitError> {
    let mut defaults = vec![false; model.types.len()];
    let mut changed = true;
    // Bound: each pass setting `changed` flips at least one entry from false to true.
    while changed {
        changed = false;
        for (index, ty) in model.types.iter().enumerate() {
            if *defaults.get(index).unwrap_or(&false) {
                continue;
            }
            if type_can_default(model, ty, role, pointer_targets, view_wrappers, &defaults)? {
                *defaults.get_mut(index).ok_or(EmitError::Malformed)? = true;
                changed = true;
            }
        }
    }
    Ok(defaults)
}

/// Returns whether `ty` can implement `Default` given current fixed-point `defaults`.
fn type_can_default(
    model: &Model<'_>,
    ty: &Type<'_>,
    role: Role,
    pointer_targets: &BTreeSet<TypeId>,
    view_wrappers: &BTreeSet<TypeId>,
    defaults: &[bool],
) -> Result<bool, EmitError> {
    let id = ty.source.type_id;
    if ty.fixed_size == Some(0) {
        return Ok(true);
    }
    if schema::is_raw_byte_sequence(model, id)? || schema::is_string_type(model, id)? {
        return Ok(true);
    }
    if let Some(inner) = schema::transparent_inner(model, id) {
        return Ok(flag_at(defaults, model, inner));
    }
    let canonical = model.canonical_id(id);
    if canonical != id {
        return Ok(flag_at(defaults, model, canonical));
    }
    if let Some(builtin) = schema::match_builtin(model, canonical) {
        return Ok(builtin.implements_default());
    }
    if schema::match_option(model, canonical).is_some() {
        return Ok(true);
    }
    if schema::match_result(model, canonical).is_some()
        || (role == Role::View && view_wrappers.contains(&canonical))
    {
        return Ok(false);
    }
    match ty.source.type_def {
        TypeDef::Primitive(_) | TypeDef::Sequence(_) | TypeDef::BitSequence(_) => Ok(true),
        TypeDef::Array { len, ty: elem } => {
            if role == Role::View && schema::is_array_cursor(model, len, elem)? {
                return Ok(true);
            }
            if len > schema::MAX_INLINE_ARRAY_LEN {
                return Ok(false);
            }
            field_can_default(model, elem, role, pointer_targets, defaults)
        }
        TypeDef::Tuple(items) => {
            if items.len() > schema::MAX_NATIVE_TUPLE_LEN {
                return Ok(false);
            }
            for item in &items {
                let item = item.map_err(|_err| EmitError::Malformed)?;
                if !field_can_default(model, item, role, pointer_targets, defaults)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        TypeDef::Composite(fields) => {
            for field in &fields {
                let field = field.map_err(|_err| EmitError::Malformed)?;
                if !model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
                    continue;
                }
                if !field_can_default(model, field.ty, role, pointer_targets, defaults)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        TypeDef::Variant(_) | TypeDef::Compact(_) => Ok(false),
    }
}

/// Returns whether a field holding `field_ty` in `role` implements `Default`.
fn field_can_default(
    model: &Model<'_>,
    field_ty: TypeId,
    role: Role,
    pointer_targets: &BTreeSet<TypeId>,
    defaults: &[bool],
) -> Result<bool, EmitError> {
    if role == Role::Input {
        let is_bytes_or_str = schema::is_raw_byte_sequence(model, field_ty)?
            || schema::is_string_type(model, field_ty)?;
        if !is_bytes_or_str {
            let (unwrapped, _) = schema::unwrap_transparent(model, field_ty)?;
            if pointer_targets.contains(&model.canonical_id(unwrapped)) {
                return Ok(false);
            }
        }
    }
    Ok(flag_at(defaults, model, field_ty))
}

/// Returns whether any data-carrying child in `children` has `true` in `flags`.
fn any_child_flag(
    model: &Model<'_>,
    children: &[TypeId],
    flags: &[bool],
) -> Result<bool, EmitError> {
    for &child in children {
        if !model.type_carries_data(child).map_err(|_err| EmitError::Malformed)? {
            continue;
        }
        if flag_at(flags, model, child) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Assigns `<Base>View` and `<Base>Decoded` names to canonical types that need a distinct view or
/// recursive one-layer decoded declaration.
fn assign_view_and_decoded_names(
    model: &Model<'_>,
    inputs: &ViewNamingInputs<'_>,
    names: &mut TypeNames,
) -> Result<ViewNameMaps, EmitError> {
    let mut view = BTreeMap::new();
    let mut decoded = BTreeMap::new();
    for (index, ty) in model.types.iter().enumerate() {
        let id = ty.source.type_id;
        if model.canonical_id(id) != id
            || ty.fixed_size == Some(0)
            || !*inputs.output_reach.get(index).unwrap_or(&false)
        {
            continue;
        }
        if !is_nominal_view_candidate(model, ty, inputs.bare_recursive_sequences) {
            continue;
        }
        let in_both = *inputs.input_reach.get(index).unwrap_or(&false);
        let distinct = *inputs.distinct_view.get(index).unwrap_or(&false);
        let is_wrapper = inputs.view_wrappers.contains(&id);
        let needs_view = (distinct && in_both) || is_wrapper;
        if !needs_view {
            continue;
        }
        let base = if id == inputs.outer_call {
            String::from("RuntimeCall")
        } else {
            String::from(names.base_name(model, id).ok_or(EmitError::Malformed)?)
        };
        let view_ident = names.claim_suffixed(&base, "View");
        let _: Option<String> = view.insert(id, view_ident);
        if is_wrapper && !matches!(ty.source.type_def, TypeDef::Sequence(_)) {
            let decoded_ident = names.claim_suffixed(&base, "Decoded");
            let _: Option<String> = decoded.insert(id, decoded_ident);
        }
    }
    Ok(ViewNameMaps { view, decoded })
}

/// Returns whether `ty` is a nominal compound type eligible for a distinct view declaration.
fn is_nominal_view_candidate(
    model: &Model<'_>,
    ty: &Type<'_>,
    bare_recursive_sequences: &BTreeSet<TypeId>,
) -> bool {
    let id = ty.source.type_id;
    let is_compound = matches!(ty.source.type_def, TypeDef::Composite(_) | TypeDef::Variant(_))
        || matches!(
            ty.source.type_def,
            TypeDef::Tuple(items) if items.len() > schema::MAX_NATIVE_TUPLE_LEN
        )
        || bare_recursive_sequences.contains(&id);
    if !is_compound {
        return false;
    }
    let lowered_native = schema::match_builtin(model, id).is_some()
        || schema::match_option(model, id).is_some()
        || schema::match_result(model, id).is_some();
    !lowered_native && schema::transparent_container_inner(model, id).is_none()
}

/// Builds ordered [`PalletCallModule`] descriptors from `model.outer_call` and call operations.
fn build_pallet_calls(
    model: &Model<'_>,
    outer_call: TypeId,
    input_lifetime: &[bool],
    input_default: &[bool],
    pointer_targets: &BTreeSet<TypeId>,
) -> Result<PalletCallTable, EmitError> {
    let outer_ty = model.type_by_id(outer_call).ok_or(EmitError::Malformed)?;
    let TypeDef::Variant(pallets) = outer_ty.source.type_def else {
        return Ok(PalletCallTable { modules: Vec::new(), by_enum: BTreeMap::new() });
    };
    let mut op_by_indices: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    for (op_index, operation) in model.operations.iter().enumerate() {
        if let OperationDefinition::Call { indices, parameters: _ } = &operation.definition {
            let _: Option<usize> = op_by_indices.insert((indices.pallet, indices.call), op_index);
        }
    }
    let mut modules = Vec::new();
    let mut by_enum = BTreeMap::new();
    let mut used_mods = BTreeSet::new();
    for pallet_var in &pallets {
        let pallet_var = pallet_var.map_err(|_err| EmitError::Malformed)?;
        let mut fields = pallet_var.fields.iter();
        let (Some(Ok(sole)), None) = (fields.next(), fields.next()) else { continue };
        let call_enum_id = model.canonical_id(sole.ty);
        let variant_raw = names::identifier(pallet_var.name, Case::Pascal)
            .map_err(|_err| EmitError::Malformed)?;
        let variant_name = rust_emit::rust_pascal_ident(&variant_raw);
        let mod_raw =
            names::identifier(pallet_var.name, Case::Snake).map_err(|_err| EmitError::Malformed)?;
        let module_name = unique_ident(&rust_emit::rust_ident(&mod_raw), &mut used_mods);
        let calls = collect_pallet_call_specs(
            model,
            pallet_var.index,
            call_enum_id,
            input_lifetime,
            input_default,
            pointer_targets,
        )?;
        let enum_needs_lifetime = calls.iter().any(|call| call.needs_lifetime);
        let has_call_named_call = calls.iter().any(|call| call.struct_name == "Call");
        let enum_name =
            if has_call_named_call { String::from("PalletCall") } else { String::from("Call") };
        let slot = modules.len();
        let _: Option<usize> = by_enum.insert(call_enum_id, slot);
        modules.push(PalletCallModule {
            pallet_index: pallet_var.index,
            variant_name,
            module_name,
            enum_name,
            call_enum_id,
            calls,
            enum_needs_lifetime,
        });
    }
    let _ = op_by_indices;
    Ok(PalletCallTable { modules, by_enum })
}

/// Builds every [`CallSpec`] for one pallet `Call` enum.
fn collect_pallet_call_specs(
    model: &Model<'_>,
    pallet_index: u8,
    call_enum_id: TypeId,
    input_lifetime: &[bool],
    input_default: &[bool],
    pointer_targets: &BTreeSet<TypeId>,
) -> Result<Vec<CallSpec>, EmitError> {
    let enum_ty = model.type_by_id(call_enum_id).ok_or(EmitError::Malformed)?;
    let TypeDef::Variant(variants) = enum_ty.source.type_def else {
        return Err(EmitError::Malformed);
    };
    let mut specs = Vec::new();
    let mut used_names = BTreeSet::new();
    for variant in &variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        let raw_name =
            names::identifier(variant.name, Case::Pascal).map_err(|_err| EmitError::Malformed)?;
        let struct_name =
            unique_pascal_ident(&rust_emit::rust_pascal_ident(&raw_name), &mut used_names);
        let spec = build_call_spec(
            model,
            pallet_index,
            &variant,
            struct_name,
            input_lifetime,
            input_default,
            pointer_targets,
        )?;
        specs.push(spec);
    }
    Ok(specs)
}

/// Builds one [`CallSpec`] from a pallet `Call` enum variant.
fn build_call_spec(
    model: &Model<'_>,
    pallet_index: u8,
    variant: &bittensor_metadata::registry::variant::Variant<'_>,
    struct_name: String,
    input_lifetime: &[bool],
    input_default: &[bool],
    pointer_targets: &BTreeSet<TypeId>,
) -> Result<CallSpec, EmitError> {
    let mut carried_raw = Vec::new();
    let mut fixed_total: Option<usize> = Some(2);
    let mut fields_named = false;
    for field in &variant.fields {
        let field = field.map_err(|_err| EmitError::Malformed)?;
        let field_ty = model.type_by_id(field.ty).ok_or(EmitError::Malformed)?;
        fixed_total = match (fixed_total, field_ty.fixed_size) {
            (Some(sum), Some(size)) => sum.checked_add(cast::widen_u32_to_usize(size)),
            (None, _) | (_, None) => None,
        };
        if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
            if field.name.is_some() {
                fields_named = true;
            }
            carried_raw.push((field.name, field.ty));
        }
    }
    let count = carried_raw.len();
    let mut fields = Vec::with_capacity(count);
    let mut used_fields = BTreeSet::new();
    let mut needs_lifetime = false;
    let mut can_default = true;
    for (position, (name, ty)) in carried_raw.into_iter().enumerate() {
        let base_ident = match name {
            Some(bytes) => {
                let raw =
                    names::identifier(bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
                rust_emit::rust_ident(&raw)
            }
            None => format!("{}", FieldName::new(None, count, position)),
        };
        let unique = unique_ident(&base_ident, &mut used_fields);
        if flag_at(input_lifetime, model, ty) {
            needs_lifetime = true;
        }
        if !field_can_default(model, ty, Role::Input, pointer_targets, input_default)? {
            can_default = false;
        }
        fields.push(CallField { name: unique, ty });
    }
    Ok(CallSpec {
        pallet_index,
        call_index: variant.index,
        struct_name,
        fields_named,
        fields,
        fixed_size: fixed_total,
        needs_lifetime,
        can_default,
    })
}

/// Inserts `base` into `used`, appending `_2`, `_3`, ... only on collision.
pub(crate) fn unique_ident(base: &str, used: &mut BTreeSet<String>) -> String {
    if used.insert(String::from(base)) {
        return String::from(base);
    }
    let mut counter: usize = 2;
    // Bound: strictly increasing `counter` terminates at the first unused suffix.
    loop {
        let candidate = format!("{base}_{counter}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        counter = counter.saturating_add(1);
    }
}

/// Inserts a `PascalCase` identifier `base` into `used`, appending `2`, `3`, ... without an
/// underscore on collision.
pub(crate) fn unique_pascal_ident(base: &str, used: &mut BTreeSet<String>) -> String {
    if used.insert(String::from(base)) {
        return String::from(base);
    }
    let mut counter: usize = 2;
    // Bound: strictly increasing `counter` terminates at the first unused suffix.
    loop {
        let candidate = format!("{base}{counter}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        counter = counter.saturating_add(1);
    }
}
