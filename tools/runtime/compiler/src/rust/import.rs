//! The `use` declarations of one generated file: each referenced item imported by name, or
//! through as many of its modules as tell it apart from every other name the file holds.
extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use crate::growth;
use crate::rust::{self, RenderError};

/// The crate an import starts at, in the order of FILE-5's three groups and then by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Root {
    /// `core`.
    Core,
    /// The `c` crate: the C interface of the base library.
    CInterface,
    /// The metadata crate of the base library.
    Metadata,
    /// The Substrate runtime crate.
    Runtime,
    /// The generated interface, `runtime_interface`.
    Interface,
    /// The `scale` crate.
    Scale,
    /// The crate that holds the file.
    Local,
}

impl Root {
    /// Returns the import group of FILE-5 the root belongs to: `core`, another crate, this
    /// crate.
    pub const fn group(self) -> u8 {
        match self {
            Self::Core => 0,
            Self::CInterface | Self::Metadata | Self::Runtime | Self::Interface | Self::Scale => 1,
            Self::Local => 2,
        }
    }

    /// Returns the first segment of a `use` path that starts at the root.
    const fn segment(self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::CInterface => "c",
            Self::Metadata => "metadata",
            Self::Runtime => "runtime",
            Self::Interface => "runtime_interface",
            Self::Scale => "scale",
            Self::Local => "crate",
        }
    }
}

/// One item a file names: the modules below its crate root, then the item.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reference {
    /// The crate it is in.
    pub root: Root,
    /// The modules below the root, then the item's name.
    pub path: Vec<String>,
}

impl Reference {
    /// Returns the reference to `path` below `root`.
    pub fn new(root: Root, path: &[&str]) -> Self {
        Self { root, path: path.iter().map(|&segment| String::from(segment)).collect() }
    }
}

/// The resolved imports of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imports {
    /// How each reference is written where it is used.
    written: BTreeMap<Reference, String>,
    /// References that resolve through a direct child module already declared in this file.
    local_children: BTreeSet<Reference>,
    /// The traits imported only for their methods, `as _`.
    traits: BTreeSet<Reference>,
}

impl Imports {
    /// The imports of a file that names no other item.
    pub const EMPTY: Self =
        Self { written: BTreeMap::new(), local_children: BTreeSet::new(), traits: BTreeSet::new() };

    /// Resolves `references` and the method-only `traits` against the names the file
    /// declares, `locals`.
    ///
    /// A reference is imported by name. Where that name is also another reference's, or a
    /// local one, its module is imported instead and the name written through it, and so on
    /// outwards until every first segment names one thing.
    pub fn resolve(
        references: &BTreeSet<Reference>,
        traits: &BTreeSet<Reference>,
        locals: &BTreeSet<String>,
    ) -> Result<Self, RenderError> {
        Self::resolve_in(&[], references, traits, locals)
    }

    /// Resolves `references` and `traits` inside the local module at `current_module`.
    pub fn resolve_in(
        current_module: &[String],
        references: &BTreeSet<Reference>,
        traits: &BTreeSet<Reference>,
        locals: &BTreeSet<String>,
    ) -> Result<Self, RenderError> {
        let entries: Vec<&Reference> = references.iter().collect();
        let mut depths: Vec<usize> =
            entries.iter().map(|entry| usize::from(needs_module_qualification(entry))).collect();
        for _ in 0..=MAX_DEPTH {
            let mut owners: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
            let mut clash = BTreeSet::new();
            // reason: one depth per entry.
            for (index, (entry, &depth)) in entries.iter().zip(&depths).enumerate() {
                let head = head(entry, depth)?;
                let target = imported(entry, depth)?;
                let is_child_mod = is_direct_child(current_module, &target);
                if locals.contains(head) && !is_child_mod {
                    let _: bool = clash.insert(index);
                }
                owners.entry(head).or_insert(Vec::new()).push(index);
            }
            for indices in owners.values() {
                let mut targets = BTreeSet::new();
                for &index in indices {
                    let entry = entries.get(index).ok_or(RenderError::Malformed)?;
                    let depth = depths.get(index).copied().ok_or(RenderError::Malformed)?;
                    let _: bool = targets.insert(imported(entry, depth)?);
                }
                if targets.len() > 1 {
                    clash.extend(indices.iter().copied());
                }
            }
            if clash.is_empty() {
                return finish_resolved(current_module, &entries, &depths, traits);
            }
            for index in clash {
                let entry = entries.get(index).ok_or(RenderError::Malformed)?;
                let depth = depths.get_mut(index).ok_or(RenderError::Malformed)?;
                if *depth < entry.path.len() {
                    *depth = depth.saturating_add(1);
                }
            }
        }
        Err(RenderError::ImportCollision)
    }

    /// Returns how `reference` is written where it is used.
    pub fn name(&self, reference: &Reference) -> Result<&str, RenderError> {
        self.written.get(reference).map(String::as_str).ok_or(RenderError::Malformed)
    }

    /// Returns the `use` declarations, one per module, in FILE-5's groups and order.
    pub fn declarations(&self) -> Result<Vec<(Root, String)>, RenderError> {
        let mut modules: BTreeMap<(Root, Vec<String>), BTreeSet<String>> = BTreeMap::new();
        for (reference, written) in &self.written {
            if self.local_children.contains(reference) {
                continue;
            }
            let depth = written.matches("::").count();
            if depth == reference.path.len() {
                continue;
            }
            let end = reference.path.len().checked_sub(depth).ok_or(RenderError::Malformed)?;
            let imported = reference.path.get(..end).ok_or(RenderError::Malformed)?;
            let (item, module) = imported.split_last().ok_or(RenderError::Malformed)?;
            let entry = modules.entry((reference.root, Vec::from(module)));
            let _: bool = entry.or_insert(BTreeSet::new()).insert(item.clone());
        }
        for reference in &self.traits {
            let (item, module) = reference.path.split_last().ok_or(RenderError::Malformed)?;
            let entry = modules.entry((reference.root, Vec::from(module)));
            let _: bool = entry.or_insert(BTreeSet::new()).insert(format!("{item} as _"));
        }
        let mut keys: Vec<(Root, Vec<String>)> = modules.keys().cloned().collect();
        keys.sort_unstable_by(|left, right| {
            right.1.len().cmp(&left.1.len()).then_with(|| right.cmp(left))
        });
        for (root, module) in keys {
            if !modules.contains_key(&(root, module.clone())) {
                continue;
            }
            let Some((child, parent)) = module.split_last() else { continue };
            let parent_key = (root, Vec::from(parent));
            let merged =
                modules.get_mut(&parent_key).is_some_and(|parent_items| parent_items.remove(child));
            if merged {
                if modules.get(&parent_key).is_some_and(BTreeSet::is_empty) {
                    let _: Option<BTreeSet<String>> = modules.remove(&parent_key);
                }
                if let Some(child_items) = modules.get_mut(&(root, module)) {
                    let _: bool = child_items.insert(String::from("self"));
                }
            }
        }
        let mut output = Vec::new();
        for ((root, module), mut items) in modules {
            let mut path = String::from(root.segment());
            for segment in &module {
                path.push_str("::");
                path.push_str(segment);
            }
            let has_self = items.remove("self");
            let mut list: Vec<&str> = Vec::with_capacity(items.len().saturating_add(1));
            if has_self {
                list.push("self");
            }
            list.extend(items.iter().map(String::as_str));
            let text = match list.as_slice() {
                ["self"] => path,
                [single] => format!("{path}::{single}"),
                several => format!("{path}::{{{}}}", several.join(", ")),
            };
            growth::push(&mut output, (root, text), rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
        }
        output.sort_unstable();
        Ok(output)
    }
}

/// Builds the final import spellings once every reference head is unique.
fn finish_resolved(
    current_module: &[String],
    entries: &[&Reference],
    depths: &[usize],
    traits: &BTreeSet<Reference>,
) -> Result<Imports, RenderError> {
    let mut written = BTreeMap::new();
    let mut local_children = BTreeSet::new();
    // reason: one depth per entry.
    for (entry, &depth) in entries.iter().zip(depths) {
        let target = imported(entry, depth)?;
        if is_direct_child(current_module, &target) {
            let _: bool = local_children.insert((*entry).clone());
        }
        let spelling = if depth == entry.path.len() {
            format!("{}::{}", entry.root.segment(), entry.path.join("::"))
        } else {
            let start = entry.path.len().checked_sub(depth.saturating_add(1));
            let tail = entry.path.get(start.ok_or(RenderError::Malformed)?..);
            tail.ok_or(RenderError::Malformed)?.join("::")
        };
        let _: Option<String> = written.insert((*entry).clone(), spelling);
    }
    Ok(Imports { written, local_children, traits: traits.clone() })
}

/// Reports whether a reference targets a free function or constant whose module must be imported
/// instead of the bare item (FILE-4).
fn needs_module_qualification(reference: &Reference) -> bool {
    if reference.path.len() < 2 {
        return false;
    }
    let Some(leaf) = reference.path.last() else { return false };
    let is_function = leaf.bytes().next().is_some_and(|byte| byte.is_ascii_lowercase());
    let is_constant = leaf.len() >= 2
        && leaf.bytes().next().is_some_and(|byte| byte.is_ascii_uppercase())
        && leaf
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_');
    is_function || is_constant
}

/// Reports whether `target` names a direct child module of `current_module`.
fn is_direct_child(current_module: &[String], target: &(Root, &[String])) -> bool {
    let (Root::Local, path) = *target else { return false };
    path.len() == current_module.len().saturating_add(1) && path.starts_with(current_module)
}

/// The most modules a reference is written through.
const MAX_DEPTH: usize = 16;

/// Returns the first segment `entry` is written with when written through `depth` modules.
fn head(entry: &Reference, depth: usize) -> Result<&str, RenderError> {
    if depth == entry.path.len() {
        return Ok(entry.root.segment());
    }
    let index = entry.path.len().checked_sub(depth.saturating_add(1));
    let index = index.ok_or(RenderError::ImportCollision)?;
    entry.path.get(index).map(String::as_str).ok_or(RenderError::Malformed)
}

/// Returns the path of the item a `use` imports for `entry` written through `depth` modules.
fn imported(entry: &Reference, depth: usize) -> Result<(Root, &[String]), RenderError> {
    if depth == entry.path.len() {
        return Ok((entry.root, &[]));
    }
    let end = entry.path.len().checked_sub(depth).ok_or(RenderError::ImportCollision)?;
    Ok((entry.root, entry.path.get(..end).ok_or(RenderError::Malformed)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_level_nested_imports_never_emit_bare_self() {
        let caller = [String::from("caller")];
        let mut references = BTreeSet::new();
        let _: bool = references.insert(Reference::new(Root::Local, &["alpha", "call_one"]));
        let _: bool =
            references.insert(Reference::new(Root::Local, &["alpha", "beta", "call_two"]));
        let _: bool = references.insert(Reference::new(Root::Local, &["alpha", "beta", "Record"]));
        let imports =
            Imports::resolve_in(&caller, &references, &BTreeSet::new(), &BTreeSet::new()).unwrap();
        let declarations = imports.declarations().unwrap();
        assert_eq!(
            declarations,
            vec![
                (Root::Local, String::from("crate::alpha")),
                (Root::Local, String::from("crate::alpha::beta::{self, Record}")),
            ]
        );
    }
}
