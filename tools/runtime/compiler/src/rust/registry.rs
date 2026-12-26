//! The wire definitions reachable from generated decoders.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::decode::FixedSizeError;
use metadata::decode::open::Metadata;
use metadata::depth::{self, Depth};
use metadata::registry::static_registry::Records;
use metadata::registry::variant::Variants;
use metadata::registry::{TypeDef, TypeId};

use crate::growth::{self, GrowError};
use crate::model::{self, Model, analysis};
use crate::rust::source::{self, Package};
use crate::rust::{self, RenderError, constant};

/// Source records per definition file. Each definition may span multiple formatted lines.
const MAX_FRAGMENT_ENTRIES: usize = 64;

/// Wire bytes per source file.
const MAX_FRAGMENT_BYTES: usize = 8_192;

/// Imports used by definition fragments of the registry.
const DEFINITION_IMPORTS: &str = "use metadata::registry::static_registry::{Definition, Entry, Records};\nuse metadata::registry::TypeId;\n";

/// The source of one reachable registry and its private source fragments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    /// The declaration of the contiguous registry arrays.
    root: String,
    /// The source fragments that form those arrays, in wire order.
    fragments: Vec<Fragment>,
}

/// One group of original types or a range of the wire bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fragment {
    /// Its private module name.
    name: String,
    /// Its constant arrays.
    source: String,
}

const _: () = assert!(
    size_of::<Registry>() == 48 && size_of::<Fragment>() == 48,
    "a registry and a fragment each hold two owned fields",
);

impl Registry {
    /// Writes the registry and any private fragments at its generated module path.
    pub(crate) fn write(
        &self,
        package: &mut Package,
        path: &[String],
        doc: &str,
    ) -> Result<(), RenderError> {
        let module = package.module(path)?;
        module.doc = String::from(doc);
        module.items.text(&self.root)?;
        if self.fragments.is_empty() {
            return Ok(());
        }
        let support = package.private_module(&[String::from("registry_parts")])?;
        support.doc = String::from("The const assembly of contiguous metadata registry arrays.");
        if support.locals.insert(String::from("join")) {
            support.items.text(JOIN)?;
        }
        for fragment in &self.fragments {
            let mut group = Vec::from(path);
            group.push(fragment.name.clone());
            let child = package.private_module(&group)?;
            child.doc = String::from("A contiguous part of the admitted metadata registry.");
            child.items.text(&fragment.source)?;
        }
        Ok(())
    }
}

/// Emits one reachable static registry using original type ids and exact zero-depth facts.
pub(crate) fn render(
    model: &Model<'_>,
    metadata: &Metadata<'_>,
    ids: &BTreeSet<TypeId>,
) -> Result<Registry, RenderError> {
    let mut registry = Registry {
        root: String::from(
            "use metadata::registry::static_registry::{Definition, Entry, Records, StaticRegistry};\nuse metadata::registry::TypeId;\n",
        ),
        fragments: Vec::new(),
    };
    let mut wire = Wire { bytes: Vec::new(), limit: metadata.bytes().len() };
    let ids: Vec<_> = ids.iter().copied().collect();
    write_tables(&mut registry, model, metadata, &ids, &mut wire)?;
    write_wire(&mut registry, &wire.bytes)?;
    source::append(
        &mut registry.root,
        format_args!(
            "\n/// The admitted source definitions for sequence validation.\npub(crate) static REGISTRY: StaticRegistry<'static> = StaticRegistry::new({}, &IDS, &ENTRIES, &BYTES);\n",
            metadata.type_count()
        ),
    );
    Ok(registry)
}

/// Writes definitions in original type order.
fn write_tables(
    registry: &mut Registry,
    model: &Model<'_>,
    metadata: &Metadata<'_>,
    ids: &[TypeId],
    wire: &mut Wire,
) -> Result<(), RenderError> {
    if ids.len() <= MAX_FRAGMENT_ENTRIES {
        return write_entries(&mut registry.root, model, metadata, ids, wire, "");
    }
    let start = registry.fragments.len();
    let (groups, tail) = ids.as_chunks::<MAX_FRAGMENT_ENTRIES>();
    let groups = groups.iter().map(<[_; MAX_FRAGMENT_ENTRIES]>::as_slice);
    for group in groups.chain([tail]).filter(|group| !group.is_empty()) {
        let first = group.first().ok_or(RenderError::Malformed)?;
        let name = format!("types_from_{}", first.get());
        let mut source = String::from(DEFINITION_IMPORTS);
        write_entries(&mut source, model, metadata, group, wire, "pub(crate) ")?;
        growth::push(&mut registry.fragments, Fragment { name, source }, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    let parts = registry.fragments.get(start..).ok_or(RenderError::Malformed)?;
    let count = ids.len();
    let root = &mut registry.root;
    source::append(
        root,
        format_args!(
            "\n/// The original ids of the reachable types.\nstatic IDS: [TypeId; {count}] = crate::registry_parts::join(TypeId::new(0), &["
        ),
    );
    for part in parts {
        source::append(root, format_args!("&{}::IDS, ", part.name));
    }
    root.push_str("]);\n");
    source::append(
        root,
        format_args!(
            "\n/// Definitions in the order of their original ids.\nstatic ENTRIES: [Entry; {count}] = crate::registry_parts::join(Entry {{ path: Records {{ start: 0, end: 0, count: 0 }}, definition: Definition::Primitive(metadata::registry::Primitive::Bool), zero_depth: None }}, &["
        ),
    );
    for part in parts {
        source::append(root, format_args!("&{}::ENTRIES, ", part.name));
    }
    root.push_str("]);\n");
    Ok(())
}

/// Writes one ordered group of definitions and its original ids.
fn write_entries(
    source: &mut String,
    model: &Model<'_>,
    metadata: &Metadata<'_>,
    ids: &[TypeId],
    wire: &mut Wire,
    visibility: &str,
) -> Result<(), RenderError> {
    let binding = if visibility.is_empty() { "static" } else { "const" };
    source.push_str("\n/// The original ids of the reachable types.\n");
    source::append(source, format_args!("{visibility}{binding} IDS: [TypeId; {}] = [", ids.len()));
    for id in ids {
        source::append(source, format_args!("TypeId::new({}), ", id.get()));
    }
    source.push_str("];\n\n/// Definitions in the order of their original ids.\n");
    source::append(
        source,
        format_args!("{visibility}{binding} ENTRIES: [Entry; {}] = [\n", ids.len()),
    );
    for &id in ids {
        let ty = model.type_by_id(id).ok_or(RenderError::Malformed)?;
        let path = wire.records(ty.source.path.len(), ty.source.path.bytes())?;
        let zero = zero_depth(metadata, id)?;
        source.push_str("Entry { path: ");
        write_records(source, path);
        source.push_str(", definition: Definition::");
        write_definition(source, wire, &ty.source.type_def)?;
        source::append(source, format_args!(", zero_depth: {zero:?} }},\n"));
    }
    source.push_str("];\n");
    Ok(())
}

/// Returns the original ids reachable from the roots, in id order.
pub(crate) fn reachable(
    model: &Model<'_>,
    roots: &[TypeId],
) -> Result<BTreeSet<TypeId>, RenderError> {
    let mut ids = BTreeSet::new();
    let mut pending = Vec::from(roots);
    // Bound: each reachable type id is inserted and expanded at most once.
    while let Some(id) = pending.pop() {
        if ids.insert(id) {
            let ty = model.type_by_id(id).ok_or(RenderError::Malformed)?;
            analysis::definition_children_bounded(
                &ty.source.type_def,
                &mut pending,
                model::MAX_PENDING_TYPES,
            )
            .map_err(RenderError::Model)?;
        }
    }
    Ok(ids)
}

/// Returns the depth required by a zero-sized type according to the actual opened metadata.
fn zero_depth(metadata: &Metadata<'_>, id: TypeId) -> Result<Option<u8>, RenderError> {
    for level in (0..=depth::MAX_TYPE_NESTING).rev() {
        let Ok(depth) = Depth::try_from_level(level) else { return Err(RenderError::Malformed) };
        match metadata.zero_sized_at_depth(id, depth) {
            Ok(true) => return Ok(Some(depth.remaining())),
            Ok(false) => return Ok(None),
            Err(FixedSizeError::NestingTooDeep) => (),
            Err(failure) => return Err(RenderError::Registry(failure)),
        }
    }
    Ok(Some(depth::MAX_TYPE_NESTING.saturating_add(1)))
}

/// Writes a definition using the actual counted source records it references.
fn write_definition(
    writer: &mut String,
    wire: &mut Wire,
    definition: &TypeDef<'_>,
) -> Result<(), RenderError> {
    match *definition {
        TypeDef::Composite(fields) => {
            writer.push_str("Composite(");
            write_records(writer, wire.records(fields.len(), fields.bytes())?);
            writer.push(')');
        }
        TypeDef::Variant(Variants::Wire(variants)) => {
            writer.push_str("Variant(");
            write_records(writer, wire.records(variants.len(), variants.bytes())?);
            writer.push(')');
        }
        TypeDef::Variant(Variants::Indexed(_) | Variants::Proof(_)) => {
            return Err(RenderError::Malformed);
        }
        TypeDef::Tuple(items) => {
            writer.push_str("Tuple(");
            write_records(writer, wire.records(items.len(), items.bytes())?);
            writer.push(')');
        }
        TypeDef::Sequence(ty) => {
            source::append(writer, format_args!("Sequence(TypeId::new({}))", ty.get()))
        }
        TypeDef::Array { len, ty } => source::append(
            writer,
            format_args!("Array {{ len: {len}, ty: TypeId::new({}) }}", ty.get()),
        ),
        TypeDef::Primitive(primitive) => source::append(
            writer,
            format_args!("Primitive(metadata::registry::Primitive::{primitive:?})"),
        ),
        TypeDef::Compact(ty) => {
            source::append(writer, format_args!("Compact(TypeId::new({}))", ty.get()))
        }
        TypeDef::BitSequence(bits) => source::append(
            writer,
            format_args!(
                "BitSequence(metadata::registry::bits::BitSequenceDef {{ store_type: TypeId::new({}), order_type: TypeId::new({}) }})",
                bits.store_type.get(),
                bits.order_type.get(),
            ),
        ),
    }
    Ok(())
}

/// The disjoint records copied from the opened metadata.
struct Wire {
    /// The concatenated record bytes.
    bytes: Vec<u8>,
    /// The size of the source metadata, which bounds the sum of its disjoint records.
    limit: usize,
}

impl Wire {
    /// Appends the exact bytes of one counted set of records.
    fn records(&mut self, count: u32, source: &[u8]) -> Result<Records, RenderError> {
        let Ok(start) = u32::try_from(self.bytes.len()) else {
            return Err(RenderError::SizeOverflow);
        };
        let next = self
            .bytes
            .len()
            .checked_add(source.len())
            .ok_or(RenderError::Growth(GrowError::LimitReached))?;
        if next > self.limit {
            return Err(RenderError::Growth(GrowError::LimitReached));
        }
        let Ok(()) = self.bytes.try_reserve(source.len()) else {
            return Err(RenderError::Growth(GrowError::OutOfMemory));
        };
        self.bytes.extend_from_slice(source);
        let Ok(end) = u32::try_from(self.bytes.len()) else {
            return Err(RenderError::SizeOverflow);
        };
        Ok(Records { start, end, count })
    }
}

/// Writes the range and count of a counted record sequence.
fn write_records(writer: &mut String, records: Records) {
    source::append(
        writer,
        format_args!(
            "Records {{ start: {}, end: {}, count: {} }}",
            record_number(records.start),
            record_number(records.end),
            record_number(records.count),
        ),
    );
}

/// The fewest digits that require grouping (ARITH-11).
const GROUPED_DIGITS: usize = 6;

/// Formats a record offset or count as a Rust decimal literal.
fn record_number(value: u32) -> String {
    literal(&format!("{value}"))
}

/// Groups a decimal literal when its width requires digit separators.
fn literal(digits: &str) -> String {
    if digits.len() < GROUPED_DIGITS {
        return String::from(digits);
    }
    constant::grouped(digits)
}

/// Writes the contiguous byte slice, partitioning only its source literal.
fn write_wire(registry: &mut Registry, bytes: &[u8]) -> Result<(), RenderError> {
    let len = bytes.len();
    let size = literal(&format!("{len}"));
    if bytes.len() <= MAX_FRAGMENT_BYTES {
        source::append(
            &mut registry.root,
            format_args!(
                "\n/// The source bytes of the counted records.\nstatic BYTES: [u8; {size}] = "
            ),
        );
        write_byte_array(&mut registry.root, bytes);
        return Ok(());
    }
    let mut offset: usize = 0;
    source::append(
        &mut registry.root,
        format_args!(
            "\n/// The source bytes of the counted records.\nstatic BYTES: [u8; {size}] = crate::registry_parts::join(0, &["
        ),
    );
    let (chunks, tail) = bytes.as_chunks::<MAX_FRAGMENT_BYTES>();
    let chunks = chunks.iter().map(<[_; MAX_FRAGMENT_BYTES]>::as_slice);
    for chunk in chunks.chain([tail]).filter(|chunk| !chunk.is_empty()) {
        let name = format!("wire_from_{offset}");
        let mut source = String::from(
            "/// The bytes of this range of the source records.\npub(crate) const BYTES: &[u8] = &",
        );
        write_byte_array(&mut source, chunk);
        source::append(&mut registry.root, format_args!("{name}::BYTES, "));
        growth::push(&mut registry.fragments, Fragment { name, source }, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
        offset = offset.checked_add(chunk.len()).ok_or(RenderError::SizeOverflow)?;
    }
    registry.root.push_str("]);\n");
    Ok(())
}

/// Writes an array of literal bytes.
fn write_byte_array(writer: &mut String, bytes: &[u8]) {
    writer.push_str("[\n");
    for byte in bytes {
        source::append(writer, format_args!("0x{byte:02X}, "));
    }
    writer.push_str("];\n");
}

/// The const helper used by the three static registry arrays.
const JOIN: &str = "/// Assembles a contiguous static array in source order.
pub(crate) const fn join<T: Copy, const LEN: usize>(first: T, mut parts: &[&[T]]) -> [T; LEN] {
    let mut array = [first; LEN];
    let mut output = array.as_mut_slice();
    let mut copied: usize = 0;
    // Bound: each pass consumes one slice from `parts` until none remain.
    while let Some((&part, remaining_parts)) = parts.split_first() {
        let mut remaining = part;
        // Bound: each pass consumes one element from `remaining` until it is empty.
        while let Some((&value, tail)) = remaining.split_first() {
            copied = copied.saturating_add(1);
            if let [slot, rest @ ..] = output {
                *slot = value;
                output = rest;
            }
            remaining = tail;
        }
        parts = remaining_parts;
    }
    assert!(copied == LEN && output.is_empty(), \"the fragments fill the generated array\");
    array
}
";
