//! The names the C target derives from scale-info paths and operation names.
use metadata::depth::DepthError;
use metadata::registry::field::Fields;
use metadata::registry::wire::ViewError;
use metadata::registry::{TypeDef, TypeId};

use crate::header::layout::Struct;
use crate::header::{self, LowerError};
use crate::model::operation::{OperationKind, OperationName};
use crate::model::{DecodedRole, Model, ModelError, Type};
use crate::names::{self, Case, DefinitionKind, FieldName, RuntimeName, TypeName};
use crate::{cast, growth};

/// One field of a scale-info definition: its name and its type.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Member<'metadata> {
    /// The scale-info name, when the field has one.
    pub name: Option<&'metadata [u8]>,
    /// The type.
    pub ty: TypeId,
}

/// Existing declarations lowered before views, whose names a new view must not take.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Prior<'prior> {
    /// Fixed-size declarations already lowered.
    pub fixed: &'prior [Struct],
    /// Dynamic input declarations already lowered.
    pub dynamic: &'prior [Struct],
    /// Canonical C names reserved for path-owning types, sorted by name.
    pub reserved: &'prior [(String, TypeId)],
}

impl Prior<'_> {
    /// Empty prior declarations, used before views are lowered.
    pub(crate) const EMPTY: Self = Self { fixed: &[], dynamic: &[], reserved: &[] };

    /// Returns whether `name` is already held by a prior declaration, a reserved path-owning type
    /// other than `owner_id`, or another declaration in `current` than `owner_id`.
    pub(crate) fn occupied(&self, current: &[Struct], name: &str, owner_id: TypeId) -> bool {
        let in_prior = self.fixed.iter().any(|existing| existing.name == name)
            || self.dynamic.iter().any(|existing| existing.name == name);
        in_prior
            || self.reserved_for_other(name, owner_id)
            || current
                .iter()
                .any(|existing| existing.name == name && existing.type_id != Some(owner_id))
    }

    /// Returns whether `name` is held by any prior, reserved, or current declaration.
    pub(crate) fn any(&self, current: &[Struct], name: &str) -> bool {
        let in_prior = self.fixed.iter().any(|existing| existing.name == name)
            || self.dynamic.iter().any(|existing| existing.name == name);
        in_prior
            || self.reserved.binary_search_by(|(candidate, _)| candidate.as_str().cmp(name)).is_ok()
            || current.iter().any(|existing| existing.name == name)
    }

    /// Returns whether `name` is reserved for a path-owning type other than `owner_id`.
    fn reserved_for_other(&self, name: &str, owner_id: TypeId) -> bool {
        let start = self.reserved.partition_point(|(candidate, _)| candidate.as_str() < name);
        self.reserved
            .get(start..)
            .into_iter()
            .flatten()
            .take_while(|(candidate, _)| candidate == name)
            .any(|&(_, id)| id != owner_id)
    }
}

/// Derives the sorted canonical C names of all path-owning types so pathless nested views do not
/// steal them.
pub(crate) fn reserved_path_names(
    lowering: &Lowering<'_, '_>,
) -> Result<Vec<(String, TypeId)>, LowerError> {
    let mut output = Vec::new();
    for ty in &lowering.model.types {
        if !ty.has_path() {
            continue;
        }
        let id = ty.source.type_id;
        let base = type_name(lowering, id)?;
        growth::push(&mut output, (base.clone(), id), header::MAX_DECLARATIONS)
            .map_err(LowerError::Growth)?;
        if ty.fixed_size.is_none() {
            let role = role_word(decoded_role(lowering, id)?);
            if !role.is_empty() {
                let terminal = rust_type_name(lowering, id)?.as_bytes();
                let view_name = append_role(&base, terminal, role)?;
                growth::push(&mut output, (view_name, id), header::MAX_DECLARATIONS)
                    .map_err(LowerError::Growth)?;
            }
        }
    }
    output.sort_unstable();
    Ok(output)
}

/// The runtime and the model one lowering reads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lowering<'lowering, 'metadata> {
    /// The names the runtime's declarations start with.
    pub runtime_name: &'lowering RuntimeName,
    /// The model being lowered.
    pub model: &'lowering Model<'metadata>,
    /// The derived Rust type name of each model type that owns a path, by model index.
    pub type_names: &'lowering [Option<String>],
    /// Declarations already lowered in earlier sections.
    pub prior: Prior<'lowering>,
}

/// Derives the Rust name of every path-owning type in `model`, indexed by model position.
pub(crate) fn derive_type_names(model: &Model<'_>) -> Result<Vec<Option<String>>, LowerError> {
    let mut owners = Vec::new();
    let mut paths: Vec<Vec<&[u8]>> = Vec::new();
    for (index, ty) in model.types.iter().enumerate() {
        if !ty.has_path() {
            continue;
        }
        let (name, modules) = ty.path.split_last().ok_or(LowerError::Malformed)?;
        let mut path = Vec::new();
        for &segment in modules {
            if !names::is_banned_module(&spell(segment, Case::Snake)?) {
                growth::push(&mut path, segment, header::MAX_DECLARATIONS)
                    .map_err(LowerError::Growth)?;
            }
        }
        growth::push(&mut path, *name, header::MAX_DECLARATIONS).map_err(LowerError::Growth)?;
        let kind = definition_kind(&ty.source.type_def);
        growth::push(&mut owners, (index, kind), header::MAX_DECLARATIONS)
            .map_err(LowerError::Growth)?;
        growth::push(&mut paths, path, header::MAX_DECLARATIONS).map_err(LowerError::Growth)?;
    }
    let mut requests = Vec::new();
    // reason: one path per owner, pushed together above.
    for (&(_, kind), path) in owners.iter().zip(&paths) {
        growth::push(&mut requests, TypeName { path, kind }, header::MAX_DECLARATIONS)
            .map_err(LowerError::Growth)?;
    }
    let spelled =
        names::rust_types(&requests).map_err(|error| LowerError::RustName(Box::new(error)))?;
    let mut output = vec![None; model.types.len()];
    // reason: `rust_types` returns one name per request, in order.
    for (&(index, _), name) in owners.iter().zip(spelled) {
        let slot = output.get_mut(index).ok_or(LowerError::Malformed)?;
        *slot = Some(name);
    }
    Ok(output)
}

/// Returns the definition kind of `definition`.
const fn definition_kind(definition: &TypeDef<'_>) -> DefinitionKind {
    match definition {
        TypeDef::Composite(_) => DefinitionKind::Composite,
        TypeDef::Variant(_) => DefinitionKind::Variant,
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => DefinitionKind::Plain,
    }
}

/// Returns the fallback noun of `definition` when dropping a banned word empties or collides.
pub(crate) const fn kind_noun(definition: &TypeDef<'_>) -> &'static str {
    match definition {
        TypeDef::Variant(_) => "Kind",
        TypeDef::Sequence(_) | TypeDef::Array { len: _, ty: _ } => "Items",
        TypeDef::Composite(_)
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => "Fields",
    }
}

/// Returns `base` without a NAME-8 banned trailing word, appending `kind_noun` when stripping
/// leaves nothing beyond the runtime prefix or another banned word.
pub(crate) fn sanitize_coined(
    lowering: &Lowering<'_, '_>,
    base: &str,
    definition: &TypeDef<'_>,
) -> String {
    let prefix = lowering.runtime_name.type_prefix.as_str();
    let Some(tail) = base.strip_prefix(prefix) else { return String::from(base) };
    let Some(stem_bytes) = names::banned_stem(tail.as_bytes()) else {
        return String::from(base);
    };
    let stem = core::str::from_utf8(stem_bytes).unwrap_or("");
    if !stem.is_empty() && names::banned_stem(stem.as_bytes()).is_none() {
        return format!("{prefix}{stem}");
    }
    format!("{prefix}{stem}{}", kind_noun(definition))
}

/// Returns `parameter`'s name, or its position's when it has none.
pub(crate) fn parameter_name(name: Option<&[u8]>, index: usize) -> Vec<u8> {
    match name {
        Some(name) => Vec::from(name),
        None => positional_name(index),
    }
}

/// Returns `source` in `case`.
pub(crate) fn spell(source: &[u8], case: Case) -> Result<String, LowerError> {
    names::identifier(source, case).map_err(LowerError::Name)
}

/// Returns `source` as a C field name.
pub(crate) fn field_identifier(source: &[u8]) -> Result<String, LowerError> {
    names::c_field_identifier(source).map_err(LowerError::Name)
}

/// Returns the text of upstream bytes, for a source path.
pub(crate) fn text(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

/// Returns the name of the field at `index` of `count` fields whose scale-info name is `name`.
pub(crate) fn field_name(name: Option<&[u8]>, count: u32, index: usize) -> Vec<u8> {
    match FieldName::new(name, cast::widen_u32_to_usize(count), index) {
        FieldName::Source(source) => Vec::from(source),
        FieldName::Position(position) => positional_name(position),
    }
}

/// Returns the name of the unnamed field at `index`.
pub(crate) fn positional_name(index: usize) -> Vec<u8> {
    format!("{}", FieldName::Position(index)).into_bytes()
}

/// Returns `path` joined by dots.
pub(crate) fn rendered_path(path: &[&[u8]]) -> String {
    let mut output = String::new();
    for (index, segment) in path.iter().enumerate() {
        if index != 0 {
            output.push('.');
        }
        output.push_str(&text(segment));
    }
    output
}

/// Returns the word a decoded type's role adds to its name.
pub(crate) const fn role_word(role: DecodedRole) -> &'static str {
    match role {
        DecodedRole::Value => "",
        DecodedRole::View => "View",
        DecodedRole::Cursor => "Cursor",
    }
}

/// Returns `base` followed by `role`, unless `role` is empty or the last word of `terminal`
/// already is `role`.
pub(crate) fn append_role(base: &str, terminal: &[u8], role: &str) -> Result<String, LowerError> {
    if role.is_empty() {
        return Ok(String::from(base));
    }
    if terminal.is_empty() {
        return Ok(format!("{base}{role}"));
    }
    let normalized = spell(terminal, Case::Snake)?;
    let role_name = spell(role.as_bytes(), Case::Snake)?;
    let last_word = normalized.rsplit('_').next().unwrap_or(&normalized);
    if last_word == role_name {
        return Ok(String::from(base));
    }
    Ok(format!("{base}{role}"))
}

/// Returns the Rust type name of the path-owning type `id`.
pub(crate) fn rust_type_name<'lowering>(
    lowering: &Lowering<'lowering, '_>,
    id: TypeId,
) -> Result<&'lowering str, LowerError> {
    let owner = lowering.model.path_owner(id).ok_or(LowerError::Malformed)?;
    lowering
        .type_names
        .get(cast::widen_u32_to_usize(owner.index))
        .and_then(Option::as_deref)
        .ok_or(LowerError::Malformed)
}

/// Returns the C type of the path-owning scale-info type `id`, flattening its Rust name
/// with the runtime prefix and scale-info module path.
pub(crate) fn type_name(lowering: &Lowering<'_, '_>, id: TypeId) -> Result<String, LowerError> {
    let owner = lowering.model.path_owner(id).ok_or(LowerError::Malformed)?;
    let (_, modules) = owner.value.path.split_last().ok_or(LowerError::Malformed)?;
    let rust_name = rust_type_name(lowering, id)?;
    let mut output = lowering.runtime_name.type_prefix.clone();
    for segment in modules {
        output.push_str(&spell(segment, Case::Pascal)?);
    }
    output.push_str(&spell(rust_name.as_bytes(), Case::Pascal)?);
    Ok(output)
}

/// Returns the `snake_case` function base of the path-owning scale-info type `id`.
pub(crate) fn type_function_name(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
) -> Result<String, LowerError> {
    let owner = lowering.model.path_owner(id).ok_or(LowerError::Malformed)?;
    let (_, modules) = owner.value.path.split_last().ok_or(LowerError::Malformed)?;
    let rust_name = rust_type_name(lowering, id)?;
    let mut output = lowering.runtime_name.file_stem.clone();
    for segment in modules {
        output.push('_');
        output.push_str(&spell(segment, Case::Snake)?);
    }
    output.push('_');
    output.push_str(&spell(rust_name.as_bytes(), Case::Snake)?);
    Ok(output)
}

/// Returns the C function of the operation `name` of `kind` that ends in `suffix`.
pub(crate) fn function_name(
    lowering: &Lowering<'_, '_>,
    kind: OperationKind,
    name: &OperationName<'_>,
    suffix: &str,
) -> Result<String, LowerError> {
    let stem = &lowering.runtime_name.file_stem;
    if kind == OperationKind::Extrinsic {
        return Ok(format!("{stem}_extrinsic_{suffix}"));
    }
    let namespace = spell(name.namespace, Case::Snake)?;
    let operation = spell(name.operation, Case::Snake)?;
    Ok(match kind {
        OperationKind::Call => format!("{stem}_call_{namespace}_{operation}_{suffix}"),
        OperationKind::Storage => format!("{stem}_storage_{namespace}_{operation}_{suffix}"),
        OperationKind::Constant => format!("{stem}_constant_{namespace}_{operation}_{suffix}"),
        OperationKind::RuntimeApi => {
            format!("{stem}_runtime_api_{namespace}_{operation}_{suffix}")
        }
        OperationKind::ViewFunction => {
            format!("{stem}_view_function_{namespace}_{operation}_{suffix}")
        }
        OperationKind::Event => format!("{stem}_event_{namespace}_{suffix}"),
        OperationKind::PalletError => format!("{stem}_error_{namespace}_{suffix}"),
        OperationKind::Extension => format!("{stem}_extension_{operation}_{suffix}"),
        OperationKind::CustomValue => format!("{stem}_custom_{operation}_{suffix}"),
        OperationKind::Extrinsic => format!("{stem}_extrinsic_{suffix}"),
    })
}

/// Returns the `PascalCase` base of the types of the operation `name`.
pub(crate) fn operation_type_base(
    lowering: &Lowering<'_, '_>,
    name: &OperationName<'_>,
) -> Result<String, LowerError> {
    Ok(format!(
        "{}{}{}",
        lowering.runtime_name.type_prefix,
        spell(name.namespace, Case::Pascal)?,
        spell(name.operation, Case::Pascal)?
    ))
}

/// Returns the `snake_case` base of the functions of the operation `name`.
pub(crate) fn operation_function_base(
    lowering: &Lowering<'_, '_>,
    name: &OperationName<'_>,
) -> Result<String, LowerError> {
    Ok(format!(
        "{}_{}_{}",
        lowering.runtime_name.file_stem,
        spell(name.namespace, Case::Snake)?,
        spell(name.operation, Case::Snake)?
    ))
}

/// Returns the type `id`.
pub(crate) fn require<'lowering, 'metadata>(
    lowering: &Lowering<'lowering, 'metadata>,
    id: TypeId,
) -> Result<&'lowering Type<'metadata>, LowerError> {
    lowering.model.type_by_id(id).ok_or(LowerError::Malformed)
}

/// Returns whether a value of `id` occupies at least one byte.
pub(crate) fn carries_data(lowering: &Lowering<'_, '_>, id: TypeId) -> Result<bool, LowerError> {
    lowering.model.type_carries_data(id).map_err(model_error)
}

/// Returns how a decoded value of `id` reaches its caller.
pub(crate) fn decoded_role(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
) -> Result<DecodedRole, LowerError> {
    lowering.model.decoded_role(id).map_err(model_error)
}

/// Returns the fields of `fields`, read once.
pub(crate) fn members<'metadata>(
    fields: &Fields<'metadata>,
) -> Result<Vec<Member<'metadata>>, LowerError> {
    let count = cast::widen_u32_to_usize(fields.len());
    let mut output = growth::with_room(count, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    for field in fields {
        let field = field.map_err(unreadable)?;
        growth::push(&mut output, Member { name: field.name, ty: field.ty }, count)
            .map_err(LowerError::Growth)?;
    }
    Ok(output)
}

/// Maps an error of a question about the model to the lowering's error of the same class.
pub(crate) const fn model_error(error: ModelError) -> LowerError {
    match error {
        ModelError::Growth(source) => LowerError::Growth(source),
        ModelError::Malformed => LowerError::Malformed,
        ModelError::NestingTooDeep => LowerError::NestingTooDeep,
    }
}

/// Maps a spent depth budget to the nesting error.
pub(crate) const fn too_deep(_: DepthError) -> LowerError {
    LowerError::NestingTooDeep
}

/// Maps an unreadable definition to a malformed model.
pub(crate) const fn unreadable(_: ViewError) -> LowerError {
    LowerError::Malformed
}
