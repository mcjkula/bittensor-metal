//! Generates `interface/src/calls.rs` and one `interface/src/calls/<pallet>.rs` file per pallet,
//! covering 100% of runtime calls with `PALLET_INDEX`, `CALL_INDEX`, `ENCODED_BYTES` (when
//! fixed-size), `encoded_len`, `encode_into`, per-pallet `Call` enum, and `RuntimeCall`.

use core::fmt::Write as _;

use crate::model::Model;
use crate::rust::File;
use crate::rust_emit::plan::{CallSpec, FieldPosition, LifetimeRef, PalletCallModule, Plan};
use crate::rust_emit::schema::Role;
use crate::rust_emit::{self, EmitError};

/// Whether the runtime outer call enum carries a `'a` lifetime parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OuterLifetime {
    /// `RuntimeCall<'a>`.
    Borrowed,
    /// `RuntimeCall`.
    Owned,
}

impl OuterLifetime {
    /// Returns `"<'a>"` or `""`.
    const fn decl(self) -> &'static str {
        match self {
            Self::Borrowed => "<'a>",
            Self::Owned => "",
        }
    }
}

/// Emits `interface/src/calls.rs` and every `interface/src/calls/<pallet>.rs` file.
pub(crate) fn emit(model: &Model<'_>, plan: &Plan, files: &mut Vec<File>) -> Result<(), EmitError> {
    let outer_lt = if plan.needs_lifetime(model, plan.outer_call(), Role::Input) {
        OuterLifetime::Borrowed
    } else {
        OuterLifetime::Owned
    };
    let calls_root = render_calls_root(plan, outer_lt)?;
    rust_emit::push_file(files, "interface/src/calls.rs", calls_root)?;
    for pallet in plan.pallets() {
        let source = render_pallet_file(model, plan, pallet, outer_lt)?;
        let path =
            format!("interface/src/calls/{}.rs", pallet.module_name.trim_start_matches("r#"));
        rust_emit::push_file(files, &path, source)?;
    }
    Ok(())
}

/// Renders `interface/src/calls.rs` with per-pallet module declarations and `RuntimeCall`.
fn render_calls_root(plan: &Plan, outer_lt: OuterLifetime) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Pallet call structs and the runtime outer [`RuntimeCall`] enum.\n")?;
    for pallet in plan.pallets() {
        writeln!(output, "pub mod {};", pallet.module_name)?;
    }
    writeln!(output)?;
    let lt_decl = outer_lt.decl();
    let outer_id = plan.outer_call().get();
    writeln!(output, "/// Runtime outer call enum covering every pallet and call.")?;
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]")?;
    writeln!(output, "pub enum RuntimeCall{lt_decl} {{")?;
    for pallet in plan.pallets() {
        let pallet_lt = if pallet.enum_needs_lifetime { "<'a>" } else { "" };
        writeln!(
            output,
            "    /// Calls of pallet `{}` (index {}).",
            pallet.variant_name, pallet.pallet_index
        )?;
        writeln!(
            output,
            "    {}({}::{}{pallet_lt}),",
            pallet.variant_name, pallet.module_name, pallet.enum_name
        )?;
    }
    writeln!(output, "}}\n")?;
    writeln!(output, "impl{lt_decl} RuntimeCall{lt_decl} {{")?;
    writeln!(output, "    /// Returns the SCALE-encoded byte length of this call.")?;
    writeln!(
        output,
        "    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(
        output,
        "        crate::codec::measure(|sink| crate::codec::encode::encode_type_{outer_id}(self, bittensor_metadata::depth::Depth::ROOT, sink))"
    )?;
    writeln!(output, "    }}\n")?;
    writeln!(
        output,
        "    /// Encodes this call into `out` and returns the number of bytes written."
    )?;
    writeln!(
        output,
        "    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(
        output,
        "        crate::codec::publish(out, |sink| crate::codec::encode::encode_type_{outer_id}(self, bittensor_metadata::depth::Depth::ROOT, sink))"
    )?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(output)
}

/// Renders one `interface/src/calls/<pallet>.rs` file.
fn render_pallet_file(
    model: &Model<'_>,
    plan: &Plan,
    pallet: &PalletCallModule,
    outer_lt: OuterLifetime,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(
        output,
        "//! Call encoders for pallet `{}` (index {}).\n",
        pallet.variant_name, pallet.pallet_index
    )?;
    let outer_lt_decl = outer_lt.decl();
    let enum_lt_decl = if pallet.enum_needs_lifetime { "<'a>" } else { "" };
    for call in &pallet.calls {
        emit_call_struct(model, plan, pallet, call, outer_lt_decl, enum_lt_decl, &mut output)?;
    }
    emit_pallet_call_enum(pallet, outer_lt_decl, enum_lt_decl, &mut output)?;
    Ok(output)
}

/// Emits one call struct, its inherent methods, and its `From` conversions to `Call` and
/// `RuntimeCall`.
fn emit_call_struct(
    model: &Model<'_>,
    plan: &Plan,
    pallet: &PalletCallModule,
    call: &CallSpec,
    outer_lt_decl: &str,
    enum_lt_decl: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let name = &call.struct_name;
    let lt_decl = if call.needs_lifetime { "<'a>" } else { "" };
    let derives = if call.can_default {
        "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]"
    } else {
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]"
    };
    writeln!(
        output,
        "/// Call `{}::{name}` (pallet {}, call {}).",
        pallet.variant_name, call.pallet_index, call.call_index
    )?;
    writeln!(output, "{derives}")?;
    if call.fields.is_empty() {
        writeln!(output, "pub struct {name};\n")?;
    } else {
        writeln!(output, "pub struct {name}{lt_decl} {{")?;
        for field in &call.fields {
            let ty_expr = plan.type_expr(
                model,
                field.ty,
                Role::Input,
                LifetimeRef::Named,
                FieldPosition::Field,
            )?;
            writeln!(output, "    pub {}: {ty_expr},", field.name)?;
        }
        writeln!(output, "}}\n")?;
    }
    emit_call_impl(model, plan, call, lt_decl, output)?;
    emit_call_from_impls(pallet, call, lt_decl, enum_lt_decl, outer_lt_decl, output)
}

/// Emits `PALLET_INDEX`, `CALL_INDEX`, optional `ENCODED_BYTES`, `encoded_len`, and `encode_into`.
fn emit_call_impl(
    model: &Model<'_>,
    plan: &Plan,
    call: &CallSpec,
    lt_decl: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let name = &call.struct_name;
    writeln!(output, "impl{lt_decl} {name}{lt_decl} {{")?;
    writeln!(output, "    /// Pallet index on the wire.")?;
    writeln!(output, "    pub const PALLET_INDEX: u8 = {};\n", call.pallet_index)?;
    writeln!(output, "    /// Call index within the pallet on the wire.")?;
    writeln!(output, "    pub const CALL_INDEX: u8 = {};\n", call.call_index)?;
    if let Some(fixed) = call.fixed_size {
        writeln!(output, "    /// Exact SCALE-encoded byte length of this call.")?;
        writeln!(output, "    pub const ENCODED_BYTES: usize = {fixed};\n")?;
    }
    writeln!(
        output,
        "    pub(crate) fn encode_fields(&self, depth: bittensor_metadata::depth::Depth, sink: &mut crate::codec::Sink<'_>) -> Result<(), crate::error::EncodeError> {{"
    )?;
    if call.fields.is_empty() {
        writeln!(output, "        let _ = (depth, sink);")?;
    } else {
        writeln!(
            output,
            "        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;"
        )?;
        for field in &call.fields {
            let value_expr = if plan.is_borrowed_pointer_field(model, field.ty) {
                format!("self.{}", field.name)
            } else {
                format!("&self.{}", field.name)
            };
            writeln!(
                output,
                "        crate::codec::encode::encode_type_{}({value_expr}, child, sink)?;",
                field.ty.get()
            )?;
        }
    }
    writeln!(output, "        Ok(())")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Returns the SCALE-encoded byte length of this call.")?;
    writeln!(
        output,
        "    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(
        output,
        "        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| self.encode_fields(depth, sink))"
    )?;
    writeln!(output, "    }}\n")?;
    writeln!(
        output,
        "    /// Encodes this call into `out` and returns the number of bytes written."
    )?;
    writeln!(
        output,
        "    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(
        output,
        "        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| self.encode_fields(depth, sink))"
    )?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits `From<CallStruct>` for both `Call` and `crate::calls::RuntimeCall`.
fn emit_call_from_impls(
    pallet: &PalletCallModule,
    call: &CallSpec,
    lt_decl: &str,
    enum_lt_decl: &str,
    outer_lt_decl: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let name = &call.struct_name;
    let enum_name = &pallet.enum_name;
    let impl_enum_lt = if !enum_lt_decl.is_empty() { enum_lt_decl } else { lt_decl };
    writeln!(output, "impl{impl_enum_lt} From<{name}{lt_decl}> for {enum_name}{enum_lt_decl} {{")?;
    writeln!(output, "    fn from(value: {name}{lt_decl}) -> Self {{")?;
    writeln!(output, "        Self::{name}(value)")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    let impl_outer_lt = if !outer_lt_decl.is_empty() { outer_lt_decl } else { lt_decl };
    writeln!(
        output,
        "impl{impl_outer_lt} From<{name}{lt_decl}> for crate::calls::RuntimeCall{outer_lt_decl} {{"
    )?;
    writeln!(output, "    fn from(value: {name}{lt_decl}) -> Self {{")?;
    writeln!(output, "        Self::{}({enum_name}::{name}(value))", pallet.variant_name)?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the per-pallet `Call` enum and `From<Call> for RuntimeCall`.
fn emit_pallet_call_enum(
    pallet: &PalletCallModule,
    outer_lt_decl: &str,
    enum_lt_decl: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let enum_name = &pallet.enum_name;
    writeln!(output, "/// All calls of pallet `{}`.", pallet.variant_name)?;
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]")?;
    writeln!(output, "pub enum {enum_name}{enum_lt_decl} {{")?;
    for call in &pallet.calls {
        let lt_decl = if call.needs_lifetime { "<'a>" } else { "" };
        writeln!(output, "    {}({}{lt_decl}),", call.struct_name, call.struct_name)?;
    }
    writeln!(output, "}}\n")?;
    let impl_outer_lt = if !outer_lt_decl.is_empty() { outer_lt_decl } else { enum_lt_decl };
    writeln!(
        output,
        "impl{impl_outer_lt} From<{enum_name}{enum_lt_decl}> for crate::calls::RuntimeCall{outer_lt_decl} {{"
    )?;
    writeln!(output, "    fn from(value: {enum_name}{enum_lt_decl}) -> Self {{")?;
    writeln!(output, "        Self::{}(value)", pallet.variant_name)?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(())
}
