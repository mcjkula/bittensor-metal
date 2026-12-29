//! Generates `interface/src/types.rs`: flat, verbatim scale-info structs and enums with native
//! Rust types (`Option`, `Result`, `&[u8]`, `&str`, `&[T]`, `Cursor<'a, T>`), core type reuse,
//! and depth-bounded recursive view wrappers.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::variant::{Variant, Variants};
use bittensor_metadata::registry::{TypeDef, TypeId};

use crate::model::{Model, Type};
use crate::names::{self, Case, FieldName};
use crate::rust_emit::plan::{self, FieldPosition, LifetimeRef, Plan};
use crate::rust_emit::schema::{self, Builtin, Role};
use crate::rust_emit::{self, EmitError};

/// Whether a generated nominal declaration takes a `'a` lifetime parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LifetimeParam {
    /// Emits `<'a>`.
    Borrowed,
    /// Emits no lifetime parameter.
    Owned,
}

impl LifetimeParam {
    /// Returns `"<'a>"` or `""`.
    const fn decl(self) -> &'static str {
        match self {
            Self::Borrowed => "<'a>",
            Self::Owned => "",
        }
    }
}

/// Whether a generated struct derives `Default`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefaultDerive {
    /// Includes `Default` in `#[derive(...)]`.
    Include,
    /// Omits `Default`.
    Omit,
}

/// Whether an enum has only fieldless variants (`#[repr(u8)]`) or carries payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnumRepr {
    /// Fieldless `#[repr(u8)]` enum with explicit `= discriminant` values.
    Fieldless,
    /// Standard Rust enum with data-carrying variants.
    DataCarrying,
}

/// Precomputed header attributes for emitting one nominal declaration.
struct DeclHeader<'header> {
    /// Public Rust type name.
    name: &'header str,
    /// Doc comment text.
    doc: &'header str,
    /// Input vs View role for field expressions.
    role: Role,
    /// Lifetime parameter mode.
    lifetime: LifetimeParam,
    /// Whether to derive `Default` on structs.
    default_derive: DefaultDerive,
}

/// Renders the complete contents of `interface/src/types.rs`.
pub(crate) fn render(model: &Model<'_>, plan: &Plan) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(
        output,
        "//! Generated runtime scale-info types with verbatim names and native Rust carriers.\n"
    )?;
    emit_builtins(plan, &mut output)?;
    emit_call_reexports(model, plan, &mut output)?;
    emit_nominal_types(model, plan, &mut output)?;
    Ok(output)
}

/// Emits builtin newtypes and core crate re-exports for builtins present in `plan`.
fn emit_builtins(plan: &Plan, output: &mut String) -> Result<(), EmitError> {
    let builtins = plan.builtins();
    if builtins.contains(&Builtin::Era) {
        writeln!(output, "pub use bittensor_runtime::era::Era;")?;
    }
    if builtins.contains(&Builtin::NetUid) {
        writeln!(output, "pub use bittensor_subtensor::weights::NetUid;")?;
    }
    if builtins.contains(&Builtin::NetUidStorageIndex) {
        writeln!(output, "pub use bittensor_subtensor::weights::NetUidStorageIndex;")?;
    }
    if builtins.contains(&Builtin::AccountId32) {
        emit_byte_newtype(
            "AccountId32",
            32,
            "32-byte Substrate account identifier (`sp_core::crypto::AccountId32`).",
            ByteOrdering::Lexicographic,
            output,
        )?;
    }
    if builtins.contains(&Builtin::H160) {
        emit_byte_newtype(
            "H160",
            20,
            "20-byte Ethereum address (`primitive_types::H160`).",
            ByteOrdering::Lexicographic,
            output,
        )?;
    }
    if builtins.contains(&Builtin::H256) {
        emit_byte_newtype(
            "H256",
            32,
            "32-byte hash (`primitive_types::H256`).",
            ByteOrdering::Lexicographic,
            output,
        )?;
    }
    if builtins.contains(&Builtin::U256) {
        emit_byte_newtype(
            "U256",
            32,
            "256-bit little-endian unsigned integer (`primitive_types::U256`).",
            ByteOrdering::LittleEndianUint,
            output,
        )?;
    }
    Ok(())
}

/// Ordering semantics for fixed-size byte-array newtypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ByteOrdering {
    /// Standard byte-by-byte lexicographic ordering (hashes and addresses).
    Lexicographic,
    /// Unsigned integer ordering on little-endian bytes (most significant byte first).
    LittleEndianUint,
}

/// Emits a fixed-size byte-array newtype with `as_bytes` and bidirectional `From` impls.
fn emit_byte_newtype(
    name: &str,
    len: usize,
    doc: &str,
    ordering: ByteOrdering,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "\n/// {doc}")?;
    match ordering {
        ByteOrdering::Lexicographic => {
            writeln!(
                output,
                "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]"
            )?;
        }
        ByteOrdering::LittleEndianUint => {
            writeln!(output, "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]")?;
        }
    }
    writeln!(output, "pub struct {name}(pub [u8; {len}]);\n")?;
    writeln!(output, "impl {name} {{")?;
    writeln!(output, "    /// Returns the underlying `{len}`-byte array.")?;
    writeln!(output, "    #[must_use]")?;
    writeln!(output, "    pub const fn as_bytes(&self) -> &[u8; {len}] {{")?;
    writeln!(output, "        &self.0")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    if ordering == ByteOrdering::LittleEndianUint {
        writeln!(output, "impl PartialOrd for {name} {{")?;
        writeln!(
            output,
            "    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {{"
        )?;
        writeln!(output, "        Some(self.cmp(other))")?;
        writeln!(output, "    }}")?;
        writeln!(output, "}}\n")?;
        writeln!(output, "impl Ord for {name} {{")?;
        writeln!(output, "    fn cmp(&self, other: &Self) -> core::cmp::Ordering {{")?;
        writeln!(output, "        self.0.iter().rev().cmp(other.0.iter().rev())")?;
        writeln!(output, "    }}")?;
        writeln!(output, "}}\n")?;
    }
    writeln!(output, "impl From<[u8; {len}]> for {name} {{")?;
    writeln!(output, "    fn from(bytes: [u8; {len}]) -> Self {{")?;
    writeln!(output, "        Self(bytes)")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    writeln!(output, "impl From<{name}> for [u8; {len}] {{")?;
    writeln!(output, "    fn from(value: {name}) -> Self {{")?;
    writeln!(output, "        value.0")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}")?;
    Ok(())
}

/// Re-exports `calls::RuntimeCall` and each pallet `Call` enum under its flat `types` name.
fn emit_call_reexports(
    model: &Model<'_>,
    plan: &Plan,
    output: &mut String,
) -> Result<(), EmitError> {
    if !plan.pallets().is_empty() {
        writeln!(output, "\npub use crate::calls::RuntimeCall;")?;
    }
    for pallet in plan.pallets() {
        if let Some(base) = plan.base_name(model, pallet.call_enum_id) {
            writeln!(
                output,
                "pub use crate::calls::{}::{} as {base};",
                pallet.module_name, pallet.enum_name
            )?;
        }
    }
    writeln!(output)?;
    Ok(())
}

/// Emits every nominal struct, enum, distinct view, and recursive view/decoded pair.
fn emit_nominal_types(
    model: &Model<'_>,
    plan: &Plan,
    output: &mut String,
) -> Result<(), EmitError> {
    for ty in &model.types {
        let id = ty.source.type_id;
        if plan.emits_nominal_in_types(model, id, Role::Input) {
            let field_role =
                if plan.is_input_reachable(model, id) { Role::Input } else { Role::View };
            let name = plan.base_name(model, id).ok_or(EmitError::Malformed)?;
            emit_declaration(model, plan, ty, name, field_role, output)?;
        }
        if plan.emits_nominal_in_types(model, id, Role::View) {
            let view_name = plan.view_name(model, id).ok_or(EmitError::Malformed)?;
            if plan.is_view_wrapper(model, id) {
                emit_recursive_view(model, plan, ty, view_name, output)?;
            } else {
                emit_declaration(model, plan, ty, view_name, Role::View, output)?;
            }
        }
    }
    Ok(())
}

/// Emits one struct, enum, wide tuple, or recursive sequence newtype under `name` in `role`.
fn emit_declaration(
    model: &Model<'_>,
    plan: &Plan,
    ty: &Type<'_>,
    name: &str,
    role: Role,
    output: &mut String,
) -> Result<(), EmitError> {
    let id = ty.source.type_id;
    let doc = type_doc(ty);
    let header = DeclHeader {
        name,
        doc: &doc,
        role,
        lifetime: if plan.needs_lifetime(model, id, role) {
            LifetimeParam::Borrowed
        } else {
            LifetimeParam::Owned
        },
        default_derive: if plan.implements_default(model, id, role) {
            DefaultDerive::Include
        } else {
            DefaultDerive::Omit
        },
    };
    match ty.source.type_def {
        TypeDef::Composite(fields) => emit_composite(model, plan, &fields, &header, output),
        TypeDef::Variant(variants) => emit_variant(model, plan, id, &variants, &header, output),
        TypeDef::Tuple(items) => emit_wide_tuple(model, plan, &items, &header, output),
        TypeDef::Sequence(elem) => emit_recursive_sequence(model, plan, elem, name, &doc, output),
        TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Ok(()),
    }
}

/// Emits a composite struct (named or tuple struct, with `From` impls on 1-field newtypes).
fn emit_composite(
    model: &Model<'_>,
    plan: &Plan,
    fields: &Fields<'_>,
    header: &DeclHeader<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = collect_carried_fields(model, fields)?;
    let lt_decl = header.lifetime.decl();
    let derives = match header.default_derive {
        DefaultDerive::Include => "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]",
        DefaultDerive::Omit => "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
    };
    writeln!(output, "/// {}", header.doc)?;
    writeln!(output, "{derives}")?;
    if !carried.named {
        let mut field_types = Vec::with_capacity(carried.items.len());
        for (_, field_ty) in &carried.items {
            field_types.push(plan.type_expr(
                model,
                *field_ty,
                header.role,
                LifetimeRef::Named,
                FieldPosition::Field,
            )?);
        }
        write!(output, "pub struct {}{lt_decl}(", header.name)?;
        for (index, field_ty) in field_types.iter().enumerate() {
            if index != 0 {
                write!(output, ", ")?;
            }
            write!(output, "pub {field_ty}")?;
        }
        writeln!(output, ");\n")?;
        if let [sole] = field_types.as_slice() {
            emit_newtype_from(header.name, lt_decl, sole, output)?;
        }
        return Ok(());
    }
    writeln!(output, "pub struct {}{lt_decl} {{", header.name)?;
    let mut used = BTreeSet::new();
    for (position, (field_name, field_ty)) in carried.items.iter().enumerate() {
        let ident = field_ident(*field_name, carried.items.len(), position, &mut used)?;
        let ty_expr = plan.type_expr(
            model,
            *field_ty,
            header.role,
            LifetimeRef::Named,
            FieldPosition::Field,
        )?;
        writeln!(output, "    pub {ident}: {ty_expr},")?;
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits bidirectional `From` conversions for a single-field tuple struct newtype.
fn emit_newtype_from(
    name: &str,
    lt_decl: &str,
    inner_ty: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "impl{lt_decl} From<{inner_ty}> for {name}{lt_decl} {{")?;
    writeln!(output, "    fn from(value: {inner_ty}) -> Self {{")?;
    writeln!(output, "        Self(value)")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    writeln!(output, "impl{lt_decl} From<{name}{lt_decl}> for {inner_ty} {{")?;
    writeln!(output, "    fn from(value: {name}{lt_decl}) -> Self {{")?;
    writeln!(output, "        value.0")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits a variant enum (uninhabited, fieldless `#[repr(u8)]`, or full data-carrying enum).
fn emit_variant(
    model: &Model<'_>,
    plan: &Plan,
    id: TypeId,
    variants: &Variants<'_>,
    header: &DeclHeader<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let repr = if schema::is_fieldless_variant(model, id)? {
        EnumRepr::Fieldless
    } else {
        EnumRepr::DataCarrying
    };
    let lt_decl = header.lifetime.decl();
    writeln!(output, "/// {}", header.doc)?;
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]")?;
    if repr == EnumRepr::Fieldless {
        writeln!(output, "#[repr(u8)]")?;
    }
    if variants.is_empty() {
        writeln!(output, "pub enum {}{lt_decl} {{}}\n", header.name)?;
        return Ok(());
    }
    writeln!(output, "pub enum {}{lt_decl} {{", header.name)?;
    let mut used_variants = BTreeSet::new();
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        emit_variant_entry(model, plan, &variant, header.role, repr, &mut used_variants, output)?;
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits one variant line or block inside a Rust enum definition.
fn emit_variant_entry(
    model: &Model<'_>,
    plan: &Plan,
    variant: &Variant<'_>,
    role: Role,
    repr: EnumRepr,
    used_variants: &mut BTreeSet<String>,
    output: &mut String,
) -> Result<(), EmitError> {
    let raw = names::identifier(variant.name, Case::Pascal).map_err(|_err| EmitError::Malformed)?;
    let var_name = plan::unique_pascal_ident(&rust_emit::rust_pascal_ident(&raw), used_variants);
    let carried = collect_carried_fields(model, &variant.fields)?;
    if carried.items.is_empty() {
        if repr == EnumRepr::Fieldless {
            writeln!(output, "    {var_name} = {},", variant.index)?;
        } else {
            writeln!(output, "    {var_name},")?;
        }
        return Ok(());
    }
    if !carried.named {
        write!(output, "    {var_name}(")?;
        for (index, (_, field_ty)) in carried.items.iter().enumerate() {
            if index != 0 {
                write!(output, ", ")?;
            }
            let ty_expr =
                plan.type_expr(model, *field_ty, role, LifetimeRef::Named, FieldPosition::Field)?;
            write!(output, "{ty_expr}")?;
        }
        writeln!(output, "),")?;
        return Ok(());
    }
    writeln!(output, "    {var_name} {{")?;
    let mut used_fields = BTreeSet::new();
    for (position, (field_name, field_ty)) in carried.items.iter().enumerate() {
        let ident = field_ident(*field_name, carried.items.len(), position, &mut used_fields)?;
        let ty_expr =
            plan.type_expr(model, *field_ty, role, LifetimeRef::Named, FieldPosition::Field)?;
        writeln!(output, "        {ident}: {ty_expr},")?;
    }
    writeln!(output, "    }},")?;
    Ok(())
}

/// Emits a tuple struct for tuples with more than 12 elements (where Rust core tuple derives stop).
fn emit_wide_tuple(
    model: &Model<'_>,
    plan: &Plan,
    items: &bittensor_metadata::registry::TypeIds<'_>,
    header: &DeclHeader<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let lt_decl = header.lifetime.decl();
    writeln!(output, "/// {}", header.doc)?;
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]")?;
    write!(output, "pub struct {}{lt_decl}(", header.name)?;
    for (index, item) in items.iter().enumerate() {
        let item = item.map_err(|_err| EmitError::Malformed)?;
        if index != 0 {
            write!(output, ", ")?;
        }
        let ty_expr =
            plan.type_expr(model, item, header.role, LifetimeRef::Named, FieldPosition::Field)?;
        write!(output, "pub {ty_expr}")?;
    }
    writeln!(output, ");\n")?;
    Ok(())
}

/// Emits a finite-sized newtype wrapper for a directly self-recursive sequence on Input.
fn emit_recursive_sequence(
    model: &Model<'_>,
    plan: &Plan,
    elem: TypeId,
    name: &str,
    doc: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let elem_ty =
        plan.type_expr(model, elem, Role::Input, LifetimeRef::Named, FieldPosition::SliceElement)?;
    writeln!(output, "/// {doc}")?;
    writeln!(output, "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]")?;
    writeln!(output, "pub struct {name}<'a>(pub &'a [{elem_ty}]);\n")?;
    Ok(())
}

/// Emits a depth-bounded borrowed encoded wrapper `<ViewName><'a>` with `.as_bytes()` and
/// `.decode()`, plus its one-layer `<DecodedName><'a>` enum/struct when not a sequence.
fn emit_recursive_view(
    model: &Model<'_>,
    plan: &Plan,
    ty: &Type<'_>,
    view_name: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let id = ty.source.type_id;
    let raw_id = id.get();
    let doc = type_doc(ty);
    let decode_ret = recursive_decode_return_type(model, plan, ty)?;
    writeln!(output, "/// Borrowed validated SCALE bytes of recursive {doc}")?;
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]")?;
    writeln!(output, "pub struct {view_name}<'a> {{")?;
    writeln!(output, "    bytes: &'a [u8],")?;
    writeln!(output, "    depth: bittensor_metadata::depth::Depth,")?;
    writeln!(output, "}}\n")?;
    writeln!(output, "impl<'a> {view_name}<'a> {{")?;
    writeln!(
        output,
        "    pub(crate) const fn new(bytes: &'a [u8], depth: bittensor_metadata::depth::Depth) -> Self {{"
    )?;
    writeln!(output, "        Self {{ bytes, depth }}")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Returns the validated SCALE bytes of this recursive value.")?;
    writeln!(output, "    #[must_use]")?;
    writeln!(output, "    pub const fn as_bytes(&self) -> &'a [u8] {{")?;
    writeln!(output, "        self.bytes")?;
    writeln!(output, "    }}\n")?;
    writeln!(
        output,
        "    /// Decodes one layer of this recursive value within the remaining depth budget."
    )?;
    writeln!(
        output,
        "    pub fn decode(&self) -> Result<{decode_ret}, crate::error::DecodeError> {{"
    )?;
    writeln!(
        output,
        "        crate::codec::decode::decode_recursive_{raw_id}(self.bytes, self.depth)"
    )?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    emit_recursive_decoded_item(model, plan, ty, &doc, output)
}

/// Computes the return type of `<ViewName>::decode(&self)`.
fn recursive_decode_return_type(
    model: &Model<'_>,
    plan: &Plan,
    ty: &Type<'_>,
) -> Result<String, EmitError> {
    let id = ty.source.type_id;
    match ty.source.type_def {
        TypeDef::Sequence(elem) => {
            let item =
                plan.type_expr(model, elem, Role::View, LifetimeRef::Named, FieldPosition::Field)?;
            Ok(format!("crate::cursor::Cursor<'a, {item}>"))
        }
        TypeDef::Composite(_) | TypeDef::Variant(_) => {
            let decoded_name = plan.decoded_name(model, id).ok_or(EmitError::Malformed)?;
            if recursive_decoded_needs_lt(model, plan, ty)? {
                Ok(format!("{decoded_name}<'a>"))
            } else {
                Ok(String::from(decoded_name))
            }
        }
        TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Err(EmitError::Malformed),
    }
}

/// Emits the one-layer `<Name>Decoded` struct/enum for a recursive composite or variant view.
fn emit_recursive_decoded_item(
    model: &Model<'_>,
    plan: &Plan,
    ty: &Type<'_>,
    doc: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    if matches!(ty.source.type_def, TypeDef::Sequence(_)) {
        return Ok(());
    }
    let id = ty.source.type_id;
    let decoded_name = plan.decoded_name(model, id).ok_or(EmitError::Malformed)?;
    let decoded_doc = format!("One decoded layer of recursive {doc}");
    let header = DeclHeader {
        name: decoded_name,
        doc: &decoded_doc,
        role: Role::View,
        lifetime: if recursive_decoded_needs_lt(model, plan, ty)? {
            LifetimeParam::Borrowed
        } else {
            LifetimeParam::Owned
        },
        default_derive: DefaultDerive::Omit,
    };
    match ty.source.type_def {
        TypeDef::Composite(fields) => emit_composite(model, plan, &fields, &header, output),
        TypeDef::Variant(variants) => emit_variant(model, plan, id, &variants, &header, output),
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Ok(()),
    }
}

/// Returns whether a one-layer `<Name>Decoded` composite or variant uses `'a` in any child field.
pub(crate) fn recursive_decoded_needs_lt(
    model: &Model<'_>,
    plan: &Plan,
    ty: &Type<'_>,
) -> Result<bool, EmitError> {
    match ty.source.type_def {
        TypeDef::Composite(fields) => fields_need_view_lt(model, plan, &fields),
        TypeDef::Variant(variants) => {
            for variant in &variants {
                let variant = variant.map_err(|_err| EmitError::Malformed)?;
                if fields_need_view_lt(model, plan, &variant.fields)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => Ok(true),
    }
}

/// Returns whether any data-carrying field in `fields` borrows `'a` in `Role::View`.
fn fields_need_view_lt(
    model: &Model<'_>,
    plan: &Plan,
    fields: &Fields<'_>,
) -> Result<bool, EmitError> {
    for field in fields {
        let field = field.map_err(|_err| EmitError::Malformed)?;
        if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)?
            && plan.needs_lifetime(model, field.ty, Role::View)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Extracted data-carrying fields of one composite or enum variant.
pub(crate) struct CarriedFields<'metadata> {
    /// Whether the original scale-info fields were named.
    pub named: bool,
    /// Data-carrying `(optional_name, type_id)` entries in wire order.
    pub items: Vec<(Option<&'metadata [u8]>, TypeId)>,
}

/// Collects data-carrying fields of `fields`.
pub(crate) fn collect_carried_fields<'fields>(
    model: &Model<'_>,
    fields: &Fields<'fields>,
) -> Result<CarriedFields<'fields>, EmitError> {
    let mut named = false;
    let mut items = Vec::new();
    for field in fields {
        let field = field.map_err(|_err| EmitError::Malformed)?;
        if field.name.is_some() {
            named = true;
        }
        if model.type_carries_data(field.ty).map_err(|_err| EmitError::Malformed)? {
            items.push((field.name, field.ty));
        }
    }
    Ok(CarriedFields { named, items })
}

/// Derives a unique escaped Rust field identifier for one struct or enum variant field.
pub(crate) fn field_ident(
    source_name: Option<&[u8]>,
    count: usize,
    position: usize,
    used: &mut BTreeSet<String>,
) -> Result<String, EmitError> {
    let base = match source_name {
        Some(bytes) => {
            let raw = names::identifier(bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
            rust_emit::rust_ident(&raw)
        }
        None => format!("{}", FieldName::new(None, count, position)),
    };
    Ok(plan::unique_ident(&base, used))
}

/// Formats a concise doc string naming the scale-info path of `ty`.
fn type_doc(ty: &Type<'_>) -> String {
    if ty.path.is_empty() {
        return format!("Generated scale-info type `{}`.", ty.source.type_id.get());
    }
    let mut path = String::new();
    for (index, segment) in ty.path.iter().enumerate() {
        if index != 0 {
            path.push_str("::");
        }
        for &byte in *segment {
            path.push(char::from(byte));
        }
    }
    format!("`{path}`.")
}
