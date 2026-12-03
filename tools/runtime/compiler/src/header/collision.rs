//! The check that no two names of the C target are one: macros, global declarations, and the
//! fields of each struct at every depth.
extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::collections::btree_map::Entry;

use metadata::depth::{Depth, DepthError};

use crate::growth::GrowError;
use crate::header::function::Declaration;
use crate::header::layout::{Field, FieldType, Struct};
use crate::header::{self, Target};
use crate::model::Model;

/// The base modules whose header stems a runtime may not take.
const BASE_MODULES: [&str; 9] =
    ["scale", "crypto", "timelock", "shield", "metadata", "runtime", "subtensor", "evm", "rpc"];

/// The macros every header defines, with their sources.
const RUNTIME_MACROS: [(&str, &str); 4] = [
    ("SPEC_VERSION", "runtime.spec_version"),
    ("TRANSACTION_VERSION", "runtime.transaction_version"),
    ("METADATA_HASH", "runtime.metadata_hash"),
    ("H", "header guard"),
];

/// Reasons the names of a target are not checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionError {
    /// A scope did not grow; the inner error says why.
    Growth(GrowError),
    /// Fields nest deeper than the metadata allows types to.
    NestingTooDeep,
}

/// Two upstream sources that take one generated name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collision {
    /// The generated name.
    pub identifier: String,
    /// The source that took it first.
    pub first: String,
    /// The source that took it second.
    pub second: String,
}

/// The names of one scope, each with the source that took it.
struct Scope<'target> {
    /// Each name with its source.
    names: BTreeMap<&'target str, String>,
    /// Most names the scope holds.
    limit: usize,
}

impl<'target> Scope<'target> {
    /// Returns an empty scope of at most `limit` names.
    const fn new(limit: usize) -> Self {
        Self { names: BTreeMap::new(), limit }
    }

    /// Adds `identifier` from `source`, or returns the collision with the source that holds it.
    fn add(
        &mut self,
        identifier: &'target str,
        source: &str,
    ) -> Result<Option<Collision>, CollisionError> {
        let full = self.names.len() >= self.limit;
        match self.names.entry(identifier) {
            Entry::Occupied(first) => Ok(Some(Collision {
                identifier: String::from(identifier),
                first: first.get().clone(),
                second: String::from(source),
            })),
            Entry::Vacant(_) if full => Err(CollisionError::Growth(GrowError::LimitReached)),
            Entry::Vacant(slot) => {
                let _: &mut String = slot.insert(String::from(source));
                Ok(None)
            }
        }
    }
}

/// Returns the first two sources of `target` that take one name, if any.
///
/// A runtime whose header stem is a base module's collides with it. The macros of the header
/// share one scope, the global declarations another, and the fields of each struct one per
/// struct and per nested struct or union, whose sources the report prefixes with the path to
/// them.
pub fn find(model: &Model<'_>, target: &Target<'_>) -> Result<Option<Collision>, CollisionError> {
    let stem = &target.runtime_name.file_stem;
    for module in BASE_MODULES {
        if stem.strip_prefix("bittensor_metal_") == Some(module) {
            return Ok(Some(Collision {
                identifier: stem.clone(),
                first: format!("metal.{module}"),
                second: model.identity.runtime_name.iter().copied().map(char::from).collect(),
            }));
        }
    }
    let mut macro_names = Scope::new(header::MAX_DECLARATIONS);
    let prefix = &target.runtime_name.macro_prefix;
    let macros: Vec<(String, &str)> =
        RUNTIME_MACROS.iter().map(|&(name, source)| (format!("{prefix}{name}"), source)).collect();
    for (name, source) in &macros {
        if let Some(found) = macro_names.add(name, source)? {
            return Ok(Some(found));
        }
    }
    for integer in &target.integers {
        if let Some(found) = macro_names.add(&integer.name, &integer.source)? {
            return Ok(Some(found));
        }
    }
    let mut names = Scope::new(header::MAX_DECLARATIONS);
    let structs = target.fixed_types.iter().chain(&target.dynamic_types).chain(&target.view_types);
    for declaration in structs {
        if let Some(found) = in_struct(&mut names, declaration)? {
            return Ok(Some(found));
        }
    }
    for declaration in &target.declarations {
        let found = match declaration {
            Declaration::Struct(value) => in_struct(&mut names, value)?,
            Declaration::Function(value) => names.add(&value.name, &value.source)?,
        };
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

/// Adds `declaration` to the global scope, then checks its fields.
fn in_struct<'target>(
    global: &mut Scope<'target>,
    declaration: &'target Struct,
) -> Result<Option<Collision>, CollisionError> {
    if let Some(found) = global.add(&declaration.name, &declaration.source)? {
        return Ok(Some(found));
    }
    in_fields(&declaration.fields, &declaration.source, Depth::ROOT)
}

/// Returns the first two fields of `values`, at any depth below `depth`, that take one name,
/// with their sources under `source`.
pub(crate) fn in_fields(
    values: &[Field],
    source: &str,
    depth: Depth,
) -> Result<Option<Collision>, CollisionError> {
    let mut fields = Scope::new(header::MAX_FIELDS);
    let mut found = None;
    for field in values {
        let field_source = field.source.as_deref().unwrap_or(&field.name);
        found = fields.add(&field.name, field_source)?;
        if found.is_some() {
            break;
        }
        if let FieldType::Fields(nested) | FieldType::UnionFields(nested) = &field.ty {
            found = in_fields(nested, field_source, depth.descend().map_err(too_deep)?)?;
        }
        if found.is_some() {
            break;
        }
    }
    Ok(found.map(|value| Collision {
        identifier: value.identifier,
        first: format!("{source}.{}", value.first),
        second: format!("{source}.{}", value.second),
    }))
}

/// Maps a spent depth budget to the nesting error.
const fn too_deep(_: DepthError) -> CollisionError {
    CollisionError::NestingTooDeep
}
