//! Generated source: text and the items it names, written out once the file's imports are
//! resolved, and the module files of one package.
extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt::{self, Write as _};

use crate::growth;
use crate::rust::import::{Imports, Reference};
use crate::rust::{self, File, RenderError};

/// Columns a doc comment line fits in.
const DOC_WIDTH: usize = 96;

/// One piece of generated source.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// Text written as it is.
    Text(String),
    /// An item of another module, written as the file's imports name it.
    Reference(Reference),
}

const _: () = assert!(size_of::<Piece>() == 32, "text or a reference");

/// Generated source whose names of other items are written once the file's imports are known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The pieces, in order.
    pieces: Vec<Piece>,
}

impl Source {
    /// The source that holds no text.
    pub const EMPTY: Self = Self { pieces: Vec::new() };

    /// Estimates the rendered character length using each reference's leaf name.
    pub(crate) fn estimated_len(&self) -> usize {
        self.pieces
            .iter()
            .map(|piece| match piece {
                Piece::Text(text) => text.len(),
                Piece::Reference(reference) => reference.path.last().map(String::len).unwrap_or(0),
            })
            .sum()
    }

    /// Appends `text`.
    pub fn text(&mut self, text: &str) -> Result<(), RenderError> {
        if let Some(Piece::Text(last)) = self.pieces.last_mut() {
            last.push_str(text);
            return Ok(());
        }
        growth::push(&mut self.pieces, Piece::Text(String::from(text)), rust::MAX_ITEMS)
            .map_err(RenderError::Growth)
    }

    /// Appends the text of `arguments`.
    pub fn line(&mut self, arguments: fmt::Arguments<'_>) -> Result<(), RenderError> {
        let mut text = String::new();
        append(&mut text, arguments);
        self.text(&text)
    }

    /// Appends the name of `reference`.
    pub fn name(&mut self, reference: Reference) -> Result<(), RenderError> {
        growth::push(&mut self.pieces, Piece::Reference(reference), rust::MAX_ITEMS)
            .map_err(RenderError::Growth)
    }

    /// Appends the pieces of `other`.
    pub fn append(&mut self, other: &Self) -> Result<(), RenderError> {
        for piece in &other.pieces {
            match piece {
                Piece::Text(text) => self.text(text)?,
                Piece::Reference(reference) => self.name(reference.clone())?,
            }
        }
        Ok(())
    }

    /// Appends `text` as a doc comment of `marker` (`///` or `//!`) at `indent`, its words
    /// wrapped to the doc width; an empty line of `text` is an empty doc line.
    ///
    /// When the opening paragraph exceeds Clippy's first-paragraph limit, it is split into a
    /// one-line summary followed by a blank line and the remaining detail.
    pub fn doc(&mut self, indent: &str, marker: &str, text: &str) -> Result<(), RenderError> {
        let split = split_long_first_paragraph(text);
        let text = split.as_deref().unwrap_or(text);
        let mut output = String::new();
        let width = DOC_WIDTH.saturating_sub(indent.len()).saturating_sub(marker.len());
        for paragraph in text.split('\n') {
            let continuation = if paragraph.starts_with("- ") { "  " } else { "" };
            let mut line = String::new();
            for word in paragraph.split(' ').filter(|word| !word.is_empty()) {
                if !line.is_empty() && line.len().saturating_add(word.len()) >= width {
                    append(&mut output, format_args!("{indent}{marker}{line}\n"));
                    line = String::from(continuation);
                }
                line.push(' ');
                line.push_str(word);
            }
            append(&mut output, format_args!("{indent}{marker}{line}\n"));
        }
        self.text(&output)
    }

    /// Returns the references the source names.
    fn references(&self) -> impl Iterator<Item = &Reference> {
        self.pieces.iter().filter_map(|piece| match piece {
            Piece::Reference(reference) => Some(reference),
            Piece::Text(_) => None,
        })
    }

    /// Returns the text, each reference written as `imports` names it.
    fn resolve(&self, imports: &Imports) -> Result<String, RenderError> {
        let mut output = String::new();
        for piece in &self.pieces {
            match piece {
                Piece::Text(text) => output.push_str(text),
                Piece::Reference(reference) => output.push_str(imports.name(reference)?),
            }
        }
        Ok(output)
    }
}

/// One module of a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// The text of its `//!` comment.
    pub doc: String,
    /// The inner attributes, for a crate root.
    pub attributes: Vec<String>,
    /// The traits it calls methods of without naming them.
    pub traits: BTreeSet<Reference>,
    /// The names its items take, which an import must not take.
    pub locals: BTreeSet<String>,
    /// Its items.
    pub items: Source,
    /// Its child modules.
    pub children: BTreeMap<String, Visibility>,
}

/// The visibility of a generated child module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    /// Visible to callers of the package.
    Public,
    /// Visible only within its parent.
    Private,
}

/// The modules of one package, by their path below its root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The modules; the root has the empty path.
    modules: BTreeMap<Vec<String>, Module>,
}

impl Module {
    /// The module that holds nothing yet.
    pub const EMPTY: Self = Self {
        doc: String::new(),
        attributes: Vec::new(),
        traits: BTreeSet::new(),
        locals: BTreeSet::new(),
        items: Source::EMPTY,
        children: BTreeMap::new(),
    };
}

impl Package {
    /// The package that holds no module yet.
    pub const EMPTY: Self = Self { modules: BTreeMap::new() };

    /// Returns the files of the package below `directory`, each module in the file its path
    /// names, the root in `lib.rs`.
    pub fn files(&self, directory: &str) -> Result<Vec<File>, RenderError> {
        let mut files = Vec::new();
        for (path, module) in &self.modules {
            let name = match path.as_slice() {
                [] => format!("{directory}/src/lib.rs"),
                modules => format!("{directory}/src/{}.rs", modules.join("/")),
            };
            let file = File { path: name, text: module_text(path, module)? };
            growth::push(&mut files, file, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        Ok(files)
    }

    /// Returns the module at `path`, after declaring it and every module above it.
    pub fn module(&mut self, path: &[String]) -> Result<&mut Module, RenderError> {
        for depth in 0..path.len() {
            let parent = path.get(..depth).ok_or(RenderError::Malformed)?;
            let child = path.get(depth).ok_or(RenderError::Malformed)?;
            let module = self.modules.entry(Vec::from(parent)).or_insert(Module::EMPTY);
            let _: &mut Visibility =
                module.children.entry(child.clone()).or_insert(Visibility::Public);
            let _: bool = module.locals.insert(child.clone());
        }
        Ok(self.modules.entry(Vec::from(path)).or_insert(Module::EMPTY))
    }

    /// Declares the last component of `path` as a private child.
    pub(crate) fn private_module(&mut self, path: &[String]) -> Result<&mut Module, RenderError> {
        let (child, parent) = path.split_last().ok_or(RenderError::Malformed)?;
        let _: &mut Module = self.module(path)?;
        let parent = self.modules.get_mut(parent).ok_or(RenderError::Malformed)?;
        let _: Option<Visibility> = parent.children.insert(child.clone(), Visibility::Private);
        self.modules.get_mut(path).ok_or(RenderError::Malformed)
    }
}

/// Returns the text of the file of `module`.
fn module_text(path: &[String], module: &Module) -> Result<String, RenderError> {
    if module.doc.is_empty() {
        return Err(RenderError::Malformed);
    }
    let mut head = Source::EMPTY;
    head.doc("", "//!", &module.doc)?;
    let mut writer = head.resolve(&Imports::EMPTY)?;
    if !module.attributes.is_empty() {
        writer.push('\n');
        for attribute in &module.attributes {
            writer.push_str(attribute);
            writer.push('\n');
        }
    }
    let references: BTreeSet<Reference> = module.items.references().cloned().collect();
    let imports = Imports::resolve_in(path, &references, &module.traits, &module.locals)?;
    let mut group = None;
    for (root, declaration) in imports.declarations()? {
        let kind = root.group();
        if group != Some(kind) {
            writer.push('\n');
            group = Some(kind);
        }
        append(&mut writer, format_args!("use {declaration};\n"));
    }
    if !module.children.is_empty() {
        writer.push('\n');
        for (child, visibility) in &module.children {
            let prefix = match visibility {
                Visibility::Public => "pub ",
                Visibility::Private => "",
            };
            append(&mut writer, format_args!("{prefix}mod {child};\n"));
        }
    }
    let items = module.items.resolve(&imports)?;
    if !items.is_empty() {
        writer.push('\n');
        writer.push_str(&items);
    }
    Ok(writer)
}

/// Maximum length of the opening doc paragraph before splitting summary from detail.
const MAX_FIRST_PARAGRAPH_CHARS: usize = 160;

/// Splits an overlong opening doc paragraph into a concise summary and a detail paragraph.
fn split_long_first_paragraph(text: &str) -> Option<String> {
    let (first, tail) = match text.split_once("\n\n") {
        Some((head, rest)) => (head, Some(rest)),
        None => (text, None),
    };
    if first.len() <= MAX_FIRST_PARAGRAPH_CHARS {
        return None;
    }
    let (summary, detail) = if let Some(dot) = first.find(". ")
        && dot < MAX_FIRST_PARAGRAPH_CHARS
        && let Some((head, rest)) = first.split_at_checked(dot.saturating_add(1))
    {
        (String::from(head), String::from(rest.trim_ascii_start()))
    } else if let Some((head, rest)) = first.split_once(", of type ")
        && head.len() < MAX_FIRST_PARAGRAPH_CHARS
    {
        (format!("{head}."), format!("Type: {rest}"))
    } else if let Some((head, rest)) = first.split_once(" (`")
        && head.len() < MAX_FIRST_PARAGRAPH_CHARS
    {
        (format!("{head}."), format!("C type: `{rest}"))
    } else if let Some((head, rest)) = first.split_once(" `")
        && !head.is_empty()
        && head.len() < MAX_FIRST_PARAGRAPH_CHARS
    {
        let trimmed = head
            .trim_end_matches(" of")
            .trim_end_matches(" for")
            .trim_end_matches(" in")
            .trim_end_matches(':');
        (format!("{trimmed}."), format!("`{rest}"))
    } else {
        (String::from("Generated runtime definition."), String::from(first))
    };
    let mut writer = format!("{summary}\n\n{detail}");
    if let Some(rest) = tail {
        writer.push_str("\n\n");
        writer.push_str(rest);
    }
    Some(writer)
}

/// Appends the text of `arguments` to `writer`.
pub fn append(writer: &mut String, arguments: fmt::Arguments<'_>) {
    // reason: writing to a `String` does not fail.
    writer.write_fmt(arguments).unwrap_or(());
}
