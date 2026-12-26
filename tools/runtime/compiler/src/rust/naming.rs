//! The Rust names of the generated packages: modules from scale-info paths and operation names,
//! derived Rust type names, and the module each type is declared in.
use metadata::registry::variant::{Variant, Variants};
use metadata::registry::{Primitive, TypeDef};

use crate::growth;
use crate::model::Model;
use crate::model::paths::{self, RustNamesError};
use crate::names::{self, Case};
use crate::rust::import::{Reference, Root};
use crate::rust::{self, RenderError};

/// The words Rust reserves, which NAME-16 keeps out of every name.
const KEYWORDS: [&str; 51] = [
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if",
    "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while",
];

/// The module of the registry's types within the interface package.
pub const REGISTRY: &str = "registry";

/// The place of one generated item: the modules from the package root, then its name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ItemPath {
    /// The modules below the package root, outermost first.
    pub module: Vec<String>,
    /// The item's own name.
    pub name: String,
}

impl ItemPath {
    /// Names the item from the selected generated package.
    pub(crate) fn reference(&self, root: Root) -> Reference {
        let mut path = self.module.clone();
        path.push(self.name.clone());
        Reference { root, path }
    }
}

/// The Rust names and modules of the model's types that own a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeNames {
    /// The place of each model type, by model index; `None` for a type without a path.
    places: Vec<Option<ItemPath>>,
}

impl TypeNames {
    /// Derives the place of every type of `model` that owns a path.
    ///
    /// A type's module is its scale-info module, below [`REGISTRY`], without the segments that
    /// NAME-9 bans, and then a module of its own named for the type. A type named as its
    /// scale-info module is declared in that module itself, as NAME-9 keeps a module from
    /// repeating its parent.
    pub fn derive(model: &Model<'_>) -> Result<Self, RenderError> {
        let owned = paths::derive_rust_names(model, rust::MAX_ITEMS).map_err(rust_name_error)?;
        let mut places = vec![None; model.types.len()];
        let mut segment_modules = Vec::new();
        let mut own_modules = Vec::new();
        for entry in owned {
            let (_, modules) = entry.path.split_last().ok_or(RenderError::Malformed)?;
            let mut module = vec![String::from(REGISTRY)];
            for &segment in modules {
                let segment_name = module_name(segment)?;
                if module.last() == Some(&segment_name) {
                    continue;
                }
                growth::push(&mut module, segment_name, rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
                growth::push(&mut segment_modules, module.clone(), rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
            }
            let own = module_name(entry.name.as_bytes())?;
            if module.last() != Some(&own) {
                growth::push(&mut module, own, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
                growth::push(&mut own_modules, module.clone(), rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
            }
            let place = places.get_mut(entry.index).ok_or(RenderError::Malformed)?;
            *place = Some(ItemPath { module, name: entry.name });
        }
        check_modules(&mut own_modules, &mut segment_modules)?;
        Ok(Self { places })
    }

    /// Returns the place of the type at model index `index`, if it owns a path.
    pub fn get(&self, index: usize) -> Option<&ItemPath> {
        self.places.get(index).and_then(Option::as_ref)
    }

    /// Returns the place of `id`'s path owner, if it owns or aliases a path.
    pub(crate) fn for_id(
        &self,
        model: &Model<'_>,
        id: metadata::registry::TypeId,
    ) -> Option<&ItemPath> {
        let owner = model.path_owner(id)?;
        self.get(crate::cast::widen_u32_to_usize(owner.index))
    }
}

/// Maps shared Rust-name derivation errors into render errors.
fn rust_name_error(failure: RustNamesError) -> RenderError {
    match failure {
        RustNamesError::Growth(error) => RenderError::Growth(error),
        RustNamesError::Malformed => RenderError::Malformed,
        RustNamesError::Name(error) => RenderError::Name(error),
        RustNamesError::RustName(error) => RenderError::RustName(error),
    }
}

/// Fails when two types share a module of their own, or one's module of its own is also a
/// scale-info module.
fn check_modules(
    own_modules: &mut [Vec<String>],
    segment_modules: &mut Vec<Vec<String>>,
) -> Result<(), RenderError> {
    segment_modules.sort_unstable();
    segment_modules.dedup();
    own_modules.sort_unstable();
    let mut previous: Option<&Vec<String>> = None;
    for module in own_modules.iter() {
        if previous == Some(module) || segment_modules.binary_search(module).is_ok() {
            return Err(RenderError::ModuleCollision { module: module.join("::") });
        }
        previous = Some(module);
    }
    Ok(())
}

/// Returns `name` when it is not a Rust keyword.
pub fn unreserved(name: String) -> Result<String, RenderError> {
    if KEYWORDS.contains(&name.as_str()) {
        return Err(RenderError::Keyword { name });
    }
    Ok(name)
}

/// Returns the module name of an upstream name: snake case, neither a keyword nor a name
/// NAME-9 bans.
pub fn module_name(source: &[u8]) -> Result<String, RenderError> {
    let spelled = unreserved(names::identifier(source, Case::Snake).map_err(RenderError::Name)?)?;
    if names::is_banned_module(&spelled) {
        return Err(RenderError::Keyword { name: spelled });
    }
    Ok(spelled)
}

/// Returns the field name of an upstream name: snake case, suffixed with `_field` when the
/// upstream name is a Rust keyword (avoiding raw identifiers per NAME-16).
pub fn field_name(source: &[u8]) -> Result<String, RenderError> {
    let spelled = names::identifier(source, Case::Snake).map_err(RenderError::Name)?;
    if spelled == "dest" {
        Ok(String::from("destination"))
    } else if KEYWORDS.contains(&spelled.as_str()) {
        Ok(format!("{spelled}_field"))
    } else {
        Ok(spelled)
    }
}

/// Spells a native variant under the pinned metadata naming decisions. The C names still come
/// from metadata.
pub(crate) fn variant_name(
    model: &Model<'_>,
    owner: &str,
    owner_path: &[&[u8]],
    variant: &Variant<'_>,
    variants: &Variants<'_>,
) -> Result<String, RenderError> {
    let (name, derived, renamed) = derive_variant_name(model, owner, owner_path, variant)?;
    for sibling in variants {
        let sibling = sibling.map_err(|_failure| RenderError::Malformed)?;
        if sibling.index == variant.index {
            continue;
        }
        let (sibling_name, sibling_derived, sibling_renamed) =
            derive_variant_name(model, owner, owner_path, &sibling)?;
        if sibling_derived == derived {
            let reported = if !renamed && sibling_renamed { sibling_name } else { name };
            return Err(RenderError::VariantNameCollision { name: format!("{owner}::{reported}") });
        }
    }
    Ok(derived)
}

/// Derives one variant's unreserved upstream name, final native spelling, and whether a rename
/// rule rewrote it.
fn derive_variant_name(
    model: &Model<'_>,
    owner: &str,
    owner_path: &[&[u8]],
    variant: &Variant<'_>,
) -> Result<(String, String, bool), RenderError> {
    let name = unreserved(spell(variant.name, Case::Pascal)?)?;
    let (derived, renamed) = if let Some(derived) = fieldless_variant_name(owner, variant) {
        (String::from(derived), true)
    } else if let Some(derived) = transaction_variant_name(model, owner_path, variant)? {
        (String::from(derived), true)
    } else if system_origin(model, owner, variant)? {
        (String::from("SystemOrigin"), true)
    } else if message_payload(model, owner, variant)? {
        (String::from("Message"), true)
    } else if !reserved_variant(&name) {
        if let Some(normalized) = error_variant_name(owner, owner_path, &name) {
            (normalized, true)
        } else {
            (name.clone(), false)
        }
    } else if byte_payload(model, variant)? {
        (String::from("Bytes"), true)
    } else {
        return Err(RenderError::Keyword { name: format!("{owner}::{name}") });
    };
    Ok((name, derived, renamed))
}

/// Normalizes an upstream variant name on an `*Error` enum so it obeys ERR-4 (`error-variant-name`).
fn error_variant_name(owner: &str, owner_path: &[&[u8]], name: &str) -> Option<String> {
    let is_error =
        owner.ends_with("Error") || owner_path.last().is_some_and(|leaf| leaf.ends_with(b"Error"));
    if !is_error {
        return None;
    }
    if let Some(stem) = name.strip_suffix("Failed")
        && !stem.is_empty()
    {
        return Some(format!("Invalid{stem}"));
    }
    if let Some(stem) = name.strip_suffix("Failure")
        && !stem.is_empty()
    {
        return Some(format!("Invalid{stem}"));
    }
    if let Some(stem) = name.strip_suffix("Error")
        && !stem.is_empty()
    {
        return Some(format!("Invalid{stem}"));
    }
    let stripped = match name.strip_prefix("Bad") {
        Some(stem) => Some(stem),
        None => name.strip_prefix("Wrong"),
    };
    if let Some(stem) = stripped
        && !stem.is_empty()
    {
        return Some(format!("Invalid{stem}"));
    }
    if matches!(name, "Generic" | "Default") {
        return Some(String::from("Unspecified"));
    }
    None
}

/// Names fieldless variants whose upstream names need a `PlainStyle` native spelling,
/// matching by owner path and upstream variant name rather than brittle wire indices.
fn fieldless_variant_name(owner: &str, variant: &Variant<'_>) -> Option<&'static str> {
    if !variant.fields.is_empty() {
        return None;
    }
    match (owner, variant.name) {
        ("sp_runtime.DispatchError", b"BadOrigin") => Some("InvalidOrigin"),
        ("pallet_balances.types.Reasons", b"Misc") => Some("NonFee"),
        ("sp_runtime.proving_trie.TrieError", b"DecoderError") => Some("MalformedTrieItem"),
        ("sp_runtime.proving_trie.TrieError", b"DecodeError") => Some("MalformedProofNode"),
        ("sp_consensus_babe.AllowedSlots", b"PrimarySlots") => Some("Primary"),
        ("sp_consensus_babe.AllowedSlots", b"PrimaryAndSecondaryPlainSlots") => {
            Some("WithSecondaryPlain")
        }
        ("sp_consensus_babe.AllowedSlots", b"PrimaryAndSecondaryVRFSlots") => {
            Some("WithSecondaryVrf")
        }
        (_, b"Other" | b"Unknown") => Some("Unspecified"),
        (_, b"Misc") => Some("NonSpecific"),
        (_, b"Custom") => Some("CustomVariant"),
        _ => None,
    }
}

/// Returns whether ENUM-3 reserves the derived native variant name.
fn reserved_variant(name: &str) -> bool {
    matches!(name, "Other" | "Unknown" | "Custom" | "Misc")
}

/// Returns the type of a variant's one unnamed field.
fn unnamed_field(variant: &Variant<'_>) -> Result<Option<metadata::registry::TypeId>, RenderError> {
    if variant.fields.len() != 1 {
        return Ok(None);
    }
    let field = variant
        .fields
        .iter()
        .next()
        .ok_or(RenderError::Malformed)?
        .map_err(|_failure| RenderError::Malformed)?;
    Ok(if field.name.is_none() { Some(field.ty) } else { None })
}

/// Names transaction validity variants with their exact unnamed payloads, independent of wire tag.
fn transaction_variant_name(
    model: &Model<'_>,
    owner: &[&[u8]],
    variant: &Variant<'_>,
) -> Result<Option<&'static str>, RenderError> {
    let [b"sp_runtime", b"transaction_validity", name] = owner else { return Ok(None) };
    let code = match (*name, variant.name) {
        (b"InvalidTransaction" | b"UnknownTransaction", b"Custom") => true,
        (b"TransactionValidityError", b"Unknown") => false,
        _ => return Ok(None),
    };
    let Some(id) = unnamed_field(variant)? else { return Ok(None) };
    let ty = model.require(id).map_err(RenderError::Model)?;
    Ok(match (code, ty.source.type_def, ty.path.as_slice()) {
        (true, TypeDef::Primitive(Primitive::U8), _) => Some("Code"),
        (
            false,
            TypeDef::Variant(_),
            [b"sp_runtime", b"transaction_validity", b"UnknownTransaction"],
        ) => Some("UnknownTransaction"),
        _ => None,
    })
}

/// Checks the System origin variant and its frame-support payload, independent of wire tag.
fn system_origin(
    model: &Model<'_>,
    owner: &str,
    variant: &Variant<'_>,
) -> Result<bool, RenderError> {
    if variant.name != b"system" || !owner.ends_with(".OriginCaller") {
        return Ok(false);
    }
    let Some(id) = unnamed_field(variant)? else { return Ok(false) };
    let ty = model.require(id).map_err(RenderError::Model)?;
    Ok(matches!(ty.path.as_slice(), [b"frame_support", b"dispatch", b"RawOrigin"]))
}

/// Checks a variant carrying a transparent SCALE `Cow<str>` message payload, independent of tag.
fn message_payload(
    model: &Model<'_>,
    _owner: &str,
    variant: &Variant<'_>,
) -> Result<bool, RenderError> {
    if !matches!(variant.name, b"Other" | b"Unknown" | b"Custom" | b"Misc") {
        return Ok(false);
    }
    let Some(id) = unnamed_field(variant)? else { return Ok(false) };
    cow_string(model, id)
}

/// Checks the unnamed primitive string field of the scale-info Cow composite.
pub(crate) fn cow_string(
    model: &Model<'_>,
    id: metadata::registry::TypeId,
) -> Result<bool, RenderError> {
    let ty = model.require(id).map_err(RenderError::Model)?;
    if ty.path.as_slice() != [b"Cow"] {
        return Ok(false);
    }
    let TypeDef::Composite(fields) = ty.source.type_def else { return Ok(false) };
    if fields.len() != 1 {
        return Ok(false);
    }
    let field = fields
        .iter()
        .next()
        .ok_or(RenderError::Malformed)?
        .map_err(|_failure| RenderError::Malformed)?;
    let child = model.require(field.ty).map_err(RenderError::Model)?;
    Ok(field.name.is_none() && child.source.type_def == TypeDef::Primitive(Primitive::Str))
}

/// Returns whether the variant holds one unnamed sequence of primitive bytes.
fn byte_payload(model: &Model<'_>, variant: &Variant<'_>) -> Result<bool, RenderError> {
    let Some(id) = unnamed_field(variant)? else { return Ok(false) };
    let ty = model.require(id).map_err(RenderError::Model)?;
    let TypeDef::Sequence(child) = ty.source.type_def else { return Ok(false) };
    let child = model.require(child).map_err(RenderError::Model)?;
    Ok(child.source.type_def == TypeDef::Primitive(Primitive::U8))
}

/// Returns `source` in `case`.
pub fn spell(source: &[u8], case: Case) -> Result<String, RenderError> {
    names::identifier(source, case).map_err(RenderError::Name)
}

/// Returns the text of upstream bytes for a doc comment, one character per byte.
pub fn text(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

#[cfg(test)]
mod tests {
    use metadata::registry::TypeDef;

    use crate::model::tests::synthetic::{self, Definition};
    use crate::model::{Identity, Model};
    use crate::rust::RenderError;
    use crate::rust::naming::variant_name;

    #[test]
    fn variant_name_detects_collisions_across_renamed_and_normalized_siblings() {
        let renamed_variants =
            [synthetic::variant("BadAccount", 0, &[]), synthetic::variant("WrongAccount", 1, &[])];
        let plain_variants =
            [synthetic::variant("alpha_beta", 0, &[]), synthetic::variant("AlphaBeta", 1, &[])];
        let wires = [
            synthetic::encode(
                0,
                &["pallet", "Error"],
                &Definition::Variant { variants: &renamed_variants },
            ),
            synthetic::encode(
                1,
                &["pallet", "Status"],
                &Definition::Variant { variants: &plain_variants },
            ),
        ];
        let types = vec![synthetic::read(&wires[0], 2, None), synthetic::read(&wires[1], 2, None)];
        let model = Model {
            identity: Identity {
                runtime_name: b"names",
                metadata_hash: [0; 32],
                spec_version: 1,
                transaction_version: 1,
            },
            operations: Vec::new(),
            types,
            position: synthetic::identity(2),
            outer_call: synthetic::id(1),
        };
        let TypeDef::Variant(error_variants) = model.types[0].source.type_def else {
            panic!("expected variant definition");
        };
        let first_error = error_variants.iter().next().unwrap().unwrap();
        assert_eq!(
            variant_name(
                &model,
                "pallet.Error",
                &[b"pallet", b"Error"],
                &first_error,
                &error_variants,
            ),
            Err(RenderError::VariantNameCollision {
                name: String::from("pallet.Error::BadAccount")
            })
        );
        let TypeDef::Variant(status_variants) = model.types[1].source.type_def else {
            panic!("expected variant definition");
        };
        let first_status = status_variants.iter().next().unwrap().unwrap();
        assert_eq!(
            variant_name(
                &model,
                "pallet.Status",
                &[b"pallet", b"Status"],
                &first_status,
                &status_variants,
            ),
            Err(RenderError::VariantNameCollision {
                name: String::from("pallet.Status::AlphaBeta"),
            })
        );
    }
}
