//! The encoder of the outer call carried by a generated signed extrinsic.

extern crate alloc;

use alloc::collections::BTreeMap;

use metadata::depth::{self, Depth};
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::Target;
use crate::header::function::{Declaration, Passing};
use crate::header::layout::{Field, FieldType, PointerTarget, Scalar};
use crate::model::Model;
use crate::rust::dynamic::{
    self, Composite, Dynamic, InputKind, InputOperation, InputRoot, native,
};
use crate::rust::import::Root;
use crate::rust::layout::{self, Layouts, abi};
use crate::rust::source::Source;
use crate::rust::{self, RenderError, export, naming};
use crate::{cast, growth};

mod input;
mod raw_address;
mod signed;
mod signing;
pub(crate) mod standalone;
mod text;
mod variant;

/// A C declaration of one metadata type reached by the outer call.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Carrier {
    /// The metadata type.
    id: TypeId,
    /// The C declaration that holds it.
    name: String,
}

const _: () = assert!(
    size_of::<Carrier>() == size_of::<String>() + size_of::<usize>(),
    "a C declaration name and its aligned type id",
);

/// A file of related checked C visitors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    /// The module at the call root.
    pub name: String,
    /// The file's module documentation.
    pub doc: String,
    /// Its imports and definitions.
    pub source: Source,
}

const _: () = assert!(size_of::<Part>() == 72, "the module name, documentation and source");

/// The checked traversal and its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Traversal {
    /// The outer call and its shared traversal.
    pub call: Source,
    /// The visitors of reachable C carriers and operation inputs.
    pub parts: Vec<Part>,
}

/// The source being generated and the C carriers whose traversal it needs.
pub(crate) struct Encoder<'target, 'metadata> {
    /// The metadata identities of the C inputs.
    model: &'target Model<'metadata>,
    /// The header and the fixed C footprints.
    declarations: abi::Declarations<'target, 'metadata>,
    /// The names of the generated walkers and their traversal order.
    names: BTreeMap<Carrier, usize>,
    /// The carriers in discovery order.
    carriers: Vec<Carrier>,
    /// The completed files of checked visitors.
    parts: Vec<Part>,
    /// Memoized fixed subtree depths indexed by model type position.
    fixed_depths: Vec<Option<u8>>,
    /// The generated call walkers.
    output: Source,
    /// Whether this call graph contains an input string.
    string: bool,
    /// Whether this call graph contains a Unicode scalar.
    character: bool,
}

/// Returns the C call carrier named in the frozen extrinsic signature.
fn outer<'target>(target: &'target Target<'_>) -> Result<&'target str, RenderError> {
    let [first, ..] = &target.extrinsic.encode_functions;
    for item in &target.declarations {
        let Declaration::Function(function) = item else { continue };
        if &function.name != first {
            continue;
        }
        let call = function.parameters.get(3).ok_or(RenderError::Malformed)?;
        if call.passing != Passing::Constant {
            return Err(RenderError::Malformed);
        }
        return Ok(&call.type_name);
    }
    Err(RenderError::Malformed)
}

/// Emits the call walkers and their shared measurement and writing operations.
pub(crate) fn render<'metadata>(
    model: &Model<'metadata>,
    target: &Target<'metadata>,
    fixed: &Layouts,
    dynamic: &Dynamic,
) -> Result<Traversal, RenderError> {
    let mut declarations = abi::Declarations::new(target, fixed);
    let call = outer(target)?;
    let sizes = [
        declarations.declaration(call, dynamic::NARROW_POINTER)?.bytes,
        declarations.declaration(call, dynamic::WIDE_POINTER)?.bytes,
    ];
    let mut encoder = Encoder {
        model,
        declarations,
        names: BTreeMap::new(),
        carriers: Vec::new(),
        parts: Vec::new(),
        fixed_depths: vec![None; model.types.len()],
        output: Source::EMPTY,
        string: false,
        character: false,
    };
    let index = encoder.schedule(model.outer_call, call)?;
    let module = carrier_module(index);
    let root = format!("{module}::visit");
    encoder.output.line(format_args!(
        "/// Bytes of the outer call's C carrier.\npub(crate) const CALL_BYTES: usize = {};\n\n\
         /// Visits the call, selecting only the active fields.\n///\n/// # Safety\n\
         /// The caller lends the selected call fields and everything they point to.\n\
         pub(crate) unsafe fn visit(input: *const u8, encoder: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n\
         // {} the call's selected fields and the objects they lend are initialized.\n\
         unsafe {{ {root}(input, Depth({}), encoder) }}\n}}\n\n",
        abi::choose(sizes), export::SAFETY_TAG, depth::MAX_TYPE_NESTING
    ))?;
    let entry = core::mem::replace(&mut encoder.output, Source::EMPTY);
    standalone::write(&mut encoder, dynamic)?;
    input::write(&mut encoder, dynamic)?;
    encoder.definitions()?;
    let mut writer = Source::EMPTY;
    writer.text(&text::CALL_BEFORE_OPTIONAL.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    if encoder.string {
        writer.text(&text::STRING.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if encoder.character {
        writer.text(&text::CHARACTER.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    writer.text(&text::CALL_AFTER_OPTIONAL.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    writer.append(&entry)?;
    Ok(Traversal { call: writer, parts: encoder.parts })
}

/// Names the file that owns a C carrier's visitor.
fn carrier_module(index: usize) -> String {
    format!("type{index}")
}

impl Encoder<'_, '_> {
    /// Writes the full closure of scheduled C carriers.
    fn definitions(&mut self) -> Result<(), RenderError> {
        let mut index = 0;
        // Bound: each scheduled C carrier is visited once up to MAX_ITEMS.
        while let Some(carrier) = self.carriers.get(index).cloned() {
            let module = carrier_module(index);
            self.output.text("use crate::extrinsic::call::{Depth, EncodeError, Encoder};\n\n")?;
            self.definition(carrier.id, &carrier.name, &module)?;
            self.finish(module, format!("Checked traversal of `{}`.", carrier.name))?;
            index = index.checked_add(1).ok_or(RenderError::SizeOverflow)?;
        }
        Ok(())
    }

    /// Records the completed output as one generated file.
    fn finish(&mut self, name: String, doc: String) -> Result<(), RenderError> {
        let source = core::mem::replace(&mut self.output, Source::EMPTY);
        let part = Part { name, doc, source };
        growth::push(&mut self.parts, part, rust::MAX_ITEMS).map_err(RenderError::Growth)
    }

    /// Schedules each declaration once before following any pointer edges.
    fn schedule(&mut self, id: TypeId, c_name: &str) -> Result<usize, RenderError> {
        let carrier = Carrier { id, name: String::from(c_name) };
        if let Some(index) = self.names.get(&carrier) {
            return Ok(*index);
        }
        if !c_name.starts_with(&self.declarations.target().runtime_name.type_prefix) {
            return Err(RenderError::Malformed);
        }
        let index = self.carriers.len();
        growth::push(&mut self.carriers, carrier.clone(), rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
        let _: Option<usize> = self.names.insert(carrier, index);
        Ok(index)
    }

    /// Names a carrier's visitor from another generated module.
    fn carrier(&mut self, id: TypeId, c_name: &str) -> Result<String, RenderError> {
        let index = self.schedule(id, c_name)?;
        let module = carrier_module(index);
        Ok(format!("crate::extrinsic::call::{module}::visit"))
    }

    /// Emits the walker for one C declaration.
    fn definition(&mut self, id: TypeId, c_name: &str, module: &str) -> Result<(), RenderError> {
        let name = "visit";
        let fields = self.declarations.named(c_name)?.fields.clone();
        let ty = self.model.require(id).map_err(RenderError::Model)?;
        if let TypeDef::Variant(variants) = ty.source.type_def
            && ty.inhabited
        {
            return variant::write(self, &variants, &fields, name, c_name, module);
        }
        self.output.line(format_args!(
            "/// Visits the active fields of `{c_name}`.\n///\n/// # Safety\n///\n\
             /// The caller initializes the active fields of `{c_name}` and lends all referenced objects.\n\
             pub(crate) unsafe fn {name}(input: *const u8, depth: Depth, encoder: &mut Encoder<'_>) -> Result<(), EncodeError> {{\n"
        ))?;
        if fields.is_empty() || !ty.inhabited {
            self.output.text(
                "    let _ = (input, depth, encoder);\n    Err(EncodeError::InvalidValue)\n}\n\n",
            )?;
            return Ok(());
        }
        self.output.text("    let _ = depth;\n")?;
        let field = Field {
            name: String::new(),
            ty: FieldType::Fields(fields),
            array_len: None,
            source: None,
        };
        self.visit(id, &field, "input", Depth::ROOT)?;
        self.output.text("    Ok(())\n}\n\n")
    }

    /// Emits the traversal of a C field known to hold `id`.
    fn visit(
        &mut self,
        id: TypeId,
        field: &Field,
        pointer: &str,
        level: Depth,
    ) -> Result<(), RenderError> {
        let ty = self.model.require(id).map_err(RenderError::Model)?;
        if ty.fixed_size == Some(0) {
            let extra = self.fixed_depth(id, level)?;
            return self.bound(level.level().saturating_add(extra));
        }
        let remaining = remaining(level);
        if let FieldType::Pointer { target, many: false } = &field.ty {
            let PointerTarget::Named(name) = target else { return Err(RenderError::Malformed) };
            let walker = self.carrier(id, name)?;
            let bytes = Self::choose(self.sizes(name)?);
            return self.unsafe_line(format_args!(
                "    encoder.indirect({pointer}, {bytes}, {remaining}, {walker})?;"
            ));
        }
        if let FieldType::Named(name) = &field.ty
            && field.array_len.is_none()
        {
            let walker = self.carrier(id, name)?;
            return self
                .unsafe_line(format_args!("    {walker}({pointer}, {remaining}, encoder)?;"));
        }
        match ty.source.type_def {
            TypeDef::Primitive(primitive) => self.primitive(primitive, pointer),
            TypeDef::Compact(child) => self.compact(child, pointer, level),
            TypeDef::Composite(fields) => {
                let ids = fields.iter().map(|item| item.map(|item| item.ty));
                let ids = ids
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_failure| RenderError::Malformed)?;
                self.members(&ids, record(field)?, pointer, level)
            }
            TypeDef::Tuple(fields) => {
                let ids = fields
                    .iter()
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_failure| RenderError::Malformed)?;
                self.members(&ids, record(field)?, pointer, level)
            }
            TypeDef::Variant(_) | TypeDef::BitSequence(_) => Err(RenderError::Malformed),
            TypeDef::Sequence(child) => self.sequence(child, record(field)?, pointer, level),
            TypeDef::Array { len, ty: child } => self.array(child, len, field, pointer, level),
        }
    }

    /// Emits primitive validation and writing through the workspace's primitive owners.
    fn primitive(&mut self, primitive: Primitive, pointer: &str) -> Result<(), RenderError> {
        if primitive == Primitive::Str {
            self.string = true;
            return self.unsafe_line(format_args!("    encoder.string({pointer})?;"));
        }
        let Some(scalar) = Scalar::of(primitive) else {
            let size = primitive.encoded_len().ok_or(RenderError::Malformed)?;
            return self.unsafe_line(format_args!("    encoder.raw_bytes({pointer}, {size})?;"));
        };
        let ty = layout::scalar_type(scalar);
        match scalar {
            Scalar::Bool => self.unsafe_line(format_args!("    encoder.boolean({pointer})?;")),
            Scalar::Char => {
                self.character = true;
                self.unsafe_line(format_args!("    encoder.character({pointer})?;"))
            }
            Scalar::U8
            | Scalar::U16
            | Scalar::U32
            | Scalar::U64
            | Scalar::I8
            | Scalar::I16
            | Scalar::I32
            | Scalar::I64 => {
                self.unsafe_line(format_args!("    encoder.scalar::<{ty}>({pointer})?;"))
            }
        }
    }

    /// Emits compact integer encoding, following the C newtype fields at offset zero.
    fn compact(&mut self, child: TypeId, pointer: &str, level: Depth) -> Result<(), RenderError> {
        let (primitive, layers) = self.compact_atom(child, level)?;
        self.bound(level.level().saturating_add(layers))?;
        let shared = "crate::extrinsic::call::";
        let atom = match primitive {
            Primitive::U8 => format!("u128::from({shared}read::<u8>({pointer}))"),
            Primitive::U16 => format!("u128::from({shared}read::<u16>({pointer}))"),
            Primitive::U32 => format!("u128::from({shared}read::<u32>({pointer}))"),
            Primitive::U64 => format!("u128::from({shared}read::<u64>({pointer}))"),
            Primitive::U128 => format!("u128::from_le_bytes({shared}read({pointer}))"),
            Primitive::Bool
            | Primitive::Char
            | Primitive::Str
            | Primitive::U256
            | Primitive::I8
            | Primitive::I16
            | Primitive::I32
            | Primitive::I64
            | Primitive::I128
            | Primitive::I256 => return Err(RenderError::Malformed),
        };
        self.unsafe_line(format_args!("    encoder.compact({atom})?;"))
    }

    /// Finds the scalar and number of edges inside a compact.
    fn compact_atom(&self, id: TypeId, level: Depth) -> Result<(Primitive, u8), RenderError> {
        let level = level.descend().map_err(rust::too_deep)?;
        let ty = self.model.require(id).map_err(RenderError::Model)?;
        match ty.source.type_def {
            TypeDef::Primitive(primitive) => Ok((primitive, 1)),
            TypeDef::Composite(fields) => {
                let mut iterator = fields.iter();
                let field = iterator
                    .next()
                    .ok_or(RenderError::Malformed)?
                    .map_err(|_failure| RenderError::Malformed)?;
                if iterator.next().is_some() {
                    return Err(RenderError::Malformed);
                }
                let (primitive, depths) = self.compact_atom(field.ty, level)?;
                Ok((primitive, depths.checked_add(1).ok_or(RenderError::SizeOverflow)?))
            }
            TypeDef::Tuple(items) => {
                let mut iterator = items.iter();
                let item = iterator
                    .next()
                    .ok_or(RenderError::Malformed)?
                    .map_err(|_failure| RenderError::Malformed)?;
                if iterator.next().is_some() {
                    return Err(RenderError::Malformed);
                }
                let (primitive, depths) = self.compact_atom(item, level)?;
                Ok((primitive, depths.checked_add(1).ok_or(RenderError::SizeOverflow)?))
            }
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => Err(RenderError::Malformed),
        }
    }

    /// Emits the children in metadata order, skipping fields absent from the C carrier.
    fn members(
        &mut self,
        ids: &[TypeId],
        fields: &[Field],
        pointer: &str,
        level: Depth,
    ) -> Result<(), RenderError> {
        if ids.is_empty() {
            return Ok(());
        }
        let level = level.descend().map_err(rust::too_deep)?;
        let offsets = self.declarations.offsets(fields)?;
        // reason: the offsets are computed from this exact list of C fields.
        let mut fields = fields.iter().zip(offsets);
        self.bound(level.level())?;
        for &id in ids {
            let ty = self.model.require(id).map_err(RenderError::Model)?;
            if ty.fixed_size == Some(0) {
                let cost = self.fixed_depth(id, level)?;
                if cost != 0 {
                    self.bound(level.level().saturating_add(cost))?;
                }
                continue;
            }
            let (field, offset) = fields.next().ok_or(RenderError::Malformed)?;
            let pointer = Self::at(pointer, offset);
            self.visit(id, field, &pointer, level)?;
        }
        if fields.next().is_some() {
            return Err(RenderError::Malformed);
        }
        Ok(())
    }

    /// Emits a checked borrow of a C sequence and visits its items in order.
    fn sequence(
        &mut self,
        child: TypeId,
        fields: &[Field],
        pointer: &str,
        level: Depth,
    ) -> Result<(), RenderError> {
        let [values, _] = fields else { return Err(RenderError::Malformed) };
        let FieldType::Pointer { target, many: true } = &values.ty else {
            return Err(RenderError::Malformed);
        };
        let element = match target {
            PointerTarget::Named(name) => FieldType::Named(name.clone()),
            PointerTarget::Scalar(scalar) => FieldType::Scalar(*scalar),
            PointerTarget::Void => return Err(RenderError::Malformed),
        };
        let item = Field { name: String::new(), ty: element, array_len: None, source: None };
        let narrow = self.declarations.field(&item, dynamic::NARROW_POINTER)?;
        let wide = self.declarations.field(&item, dynamic::WIDE_POINTER)?;
        let size = Self::choose([narrow.bytes, wide.bytes]);
        let align = Self::choose([narrow.align, wide.align]);
        self.output.text("    {\n")?;
        self.output.line(format_args!("    // {} the caller initializes the sequence carrier and lends its elements.\n    let (values, count) = unsafe {{ encoder.sequence({pointer}, {size}, {align}) }}?;\n", export::SAFETY_TAG))?;
        let level = level.descend().map_err(rust::too_deep)?;
        let edges = level.level();
        self.output.line(format_args!(
            "    if count != 0 {{\n        let _: Depth = depth.enter({edges})?;\n    }}\n"
        ))?;
        if item.ty == FieldType::Scalar(Scalar::U8)
            && self.model.require(child).map_err(RenderError::Model)?.source.type_def
                == TypeDef::Primitive(Primitive::U8)
        {
            self.unsafe_line(format_args!("    encoder.raw_bytes(values, count)?;"))?;
        } else {
            self.output.text("    for index in 0..count {\n")?;
            self.output.line(format_args!(
                "    let item = values.wrapping_add(index.saturating_mul({size}));\n"
            ))?;
            self.visit(child, &item, "item", level)?;
            self.output.text("    }\n")?;
        }
        self.output.text("    }\n")
    }

    /// Emits the elements of a C array, including C's flattened nested fixed arrays.
    fn array(
        &mut self,
        child: TypeId,
        len: u32,
        field: &Field,
        pointer: &str,
        level: Depth,
    ) -> Result<(), RenderError> {
        if self.model.require(child).map_err(RenderError::Model)?.source.type_def
            == TypeDef::Primitive(Primitive::U8)
        {
            self.bound(level.level().saturating_add(1))?;
            return self.unsafe_line(format_args!("    encoder.raw_bytes({pointer}, {len})?;"));
        }
        let field = if field.name.is_empty()
            && field.source.is_none()
            && field.array_len.is_none()
            && let FieldType::Fields(children) = &field.ty
        {
            let [value] = children.as_slice() else { return Err(RenderError::Malformed) };
            value
        } else {
            field
        };
        let count = field.array_len.unwrap_or(1);
        let item_len = count.checked_div(len).ok_or(RenderError::Malformed)?;
        if item_len.checked_mul(len) != Some(count) {
            return Err(RenderError::Malformed);
        }
        let mut item = field.clone();
        item.array_len = if item_len == 1 { None } else { Some(item_len) };
        let size = Self::choose([
            self.declarations.field(&item, dynamic::NARROW_POINTER)?.bytes,
            self.declarations.field(&item, dynamic::WIDE_POINTER)?.bytes,
        ]);
        let level = level.descend().map_err(rust::too_deep)?;
        self.bound(level.level())?;
        let number = level.level();
        let item_pointer = format!("item_{number}");
        self.output.line(format_args!("    let count_{number}: usize = {len};\n    for index_{number} in 0..count_{number} {{\n    let {item_pointer} = ({pointer}).wrapping_add(index_{number}.saturating_mul({size}));\n"))?;
        self.visit(child, &item, &item_pointer, level)?;
        self.output.text("    }\n")
    }

    /// Returns the greatest depth of a fixed subtree omitted from the C carrier.
    fn fixed_depth(&mut self, id: TypeId, level: Depth) -> Result<u8, RenderError> {
        let index = self.model.type_index(id).ok_or(RenderError::Malformed)?;
        let slot = cast::widen_u32_to_usize(index);
        if let Some(Some(cached)) = self.fixed_depths.get(slot).copied() {
            level.require(cached).map_err(rust::too_deep)?;
            return Ok(cached);
        }
        let ty = self.model.types.get(slot).ok_or(RenderError::Malformed)?;
        let ids = match ty.source.type_def {
            TypeDef::Composite(fields) => fields
                .iter()
                .map(|item| item.map(|item| item.ty))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_failure| RenderError::Malformed)?,
            TypeDef::Tuple(fields) => fields
                .iter()
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_failure| RenderError::Malformed)?,
            TypeDef::Array { len, ty } if len != 0 => vec![ty],
            TypeDef::Compact(child) => vec![child],
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Primitive(_)
            | TypeDef::BitSequence(_) => return Ok(0),
        };
        let mut depth: u8 = 0;
        for child in ids {
            let inner = self.fixed_depth(child, level.descend().map_err(rust::too_deep)?)?;
            depth = depth.max(inner.checked_add(1).ok_or(RenderError::NestingTooDeep)?);
        }
        if let Some(entry) = self.fixed_depths.get_mut(slot) {
            *entry = Some(depth);
        }
        Ok(depth)
    }

    /// Returns both sizes of a named C carrier.
    fn sizes(&mut self, name: &str) -> Result<[u32; 2], RenderError> {
        Ok([
            self.declarations.declaration(name, dynamic::NARROW_POINTER)?.bytes,
            self.declarations.declaration(name, dynamic::WIDE_POINTER)?.bytes,
        ])
    }

    /// Emits a layout constant qualified from this module.
    fn choose(values: [u32; 2]) -> String {
        abi::choose_with(values, "crate::extrinsic::call::")
    }

    /// Names the pointer to a C field at `offset` in `base`.
    fn at(base: &str, offset: [u32; 2]) -> String {
        if offset == [0, 0] {
            String::from(base)
        } else {
            format!("({base}).wrapping_add({})", Self::choose(offset))
        }
    }

    /// Emits admission of `edges` metadata edges.
    fn bound(&mut self, edges: u8) -> Result<(), RenderError> {
        if edges != 0 {
            self.output.line(format_args!("    let _: Depth = depth.enter({edges})?;\n"))?;
        }
        Ok(())
    }

    /// Emits a selected read or traversal in the caller's admitted input.
    fn unsafe_line(&mut self, code: core::fmt::Arguments<'_>) -> Result<(), RenderError> {
        self.output.line(format_args!(
            "    // {} the caller initializes the selected C field and lends its pointees.\n    unsafe {{ {code} }}\n",
            export::SAFETY_TAG
        ))
    }
}

/// Returns the C fields of an anonymous struct.
fn record(field: &Field) -> Result<&[Field], RenderError> {
    let FieldType::Fields(fields) = &field.ty else { return Err(RenderError::Malformed) };
    Ok(fields)
}

/// Spells the depth after the inline C fields traversed from a named carrier.
fn remaining(level: Depth) -> String {
    if level.is_root() { String::from("depth") } else { format!("depth.enter({})?", level.level()) }
}

/// Renders the three C exports, their extension input and shared framing.
pub(crate) fn write_exports(
    package: &mut rust::source::Package,
    target: &Target<'_>,
    dynamic: &Dynamic,
    extrinsic: &rust::extrinsic::Extrinsic,
) -> Result<(), RenderError> {
    let address_tag = extrinsic.tags.address;
    let signature_tags = extrinsic.tags.signatures;
    let module =
        package.module(&[String::from(rust::extrinsic::EXTRINSIC), String::from("signed")])?;
    module.doc = String::from("The C encoders of signed extrinsics.");
    let writer = &mut module.items;
    writer.text(&signed::SOURCE.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    extension_inputs(writer, target, dynamic)?;
    let schemes = ["Ed25519", "Sr25519", "Ecdsa"];
    // reason: one name, tag and export per signature scheme.
    for ((scheme, tag), function) in
        schemes.into_iter().zip(signature_tags).zip(&target.extrinsic.encode_functions)
    {
        write_export(writer, scheme, [address_tag, tag], function)?;
    }
    match (extrinsic.tags.raw_address, &target.extrinsic.raw_address_encode_functions) {
        (Some(raw_tag), Some(functions)) => {
            raw_address::write(package, raw_tag, signature_tags, functions)?;
        }
        (None, None) => {}
        (Some(_), None) | (None, Some(_)) => return Err(RenderError::Malformed),
    }
    signing::write(package, target, dynamic, extrinsic)
}

/// Writes the input that groups the generated C extension inputs in metadata order.
fn extension_inputs(
    writer: &mut Source,
    target: &Target<'_>,
    dynamic: &Dynamic,
) -> Result<(), RenderError> {
    let declaration = target
        .declarations
        .iter()
        .filter_map(|item| match item {
            Declaration::Struct(item) if item.name == target.extrinsic.extensions_type => {
                Some(item)
            }
            Declaration::Struct(_) | Declaration::Function(_) => None,
        })
        .next()
        .ok_or(RenderError::Malformed)?;
    let mut parts = Vec::new();
    let mut capacity: u32 = 0;
    let mut footprint = [abi::Layout::EMPTY; 2];
    writer.text("\n/// The C transaction extensions in metadata order.\n#[derive(Debug, Clone, Copy)]\n#[repr(C)]\npub struct TransactionExtensions {\n")?;
    for field in &declaration.fields {
        let FieldType::Named(c_name) = &field.ty else { return Err(RenderError::Malformed) };
        let (operation, composite, root) = extension_input(dynamic, c_name)?;
        let InputKind::Extension([value, _]) = operation.kind else {
            return Err(RenderError::Malformed);
        };
        let rust_field = extension_field_name(field)?;
        writer.line(format_args!(
            "    /// The fields of `{}`.\n    {rust_field}: ",
            operation.source
        ))?;
        writer.name(native::reference(dynamic, root, Root::Local)?)?;
        writer.text(",\n")?;
        // reason: both arrays hold one extent for each C pointer width.
        for (group, (bytes, align)) in footprint.iter_mut().zip(composite.layout) {
            group.push(abi::Layout { bytes, align })?;
        }
        if value != 0 {
            let part = (rust_field, value, root);
            growth::push(&mut parts, part, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
            capacity = capacity.checked_add(value).ok_or(RenderError::SizeOverflow)?;
        }
    }
    let [narrow, wide] = footprint;
    let bytes = abi::choose([narrow.padded()?, wide.padded()?]);
    writer.line(format_args!("}}\n\nconst _: () = assert!(size_of::<TransactionExtensions>() == {bytes}, \"the C extension aggregate has the generated layout\");\n"))?;
    writer.line(format_args!("\n/// The maximum encoded size of the explicit extensions.\nconst EXTENSION_BYTES: usize = {capacity};\n"))?;
    let prefix = if capacity == 0 { "_" } else { "" };
    writer.line(format_args!(
        "\n/// Writes only the explicit extensions.\n///\n/// # Safety\n\
         /// The caller initializes the explicit fields and lends them for the call.\n\
         unsafe fn encode_extensions({prefix}input: *const TransactionExtensions, {prefix}output: &mut [u8; EXTENSION_BYTES]) -> Result<usize, EncodeError> {{\n"
    ))?;
    if capacity == 0 {
        return writer.text("    Ok(0)\n}\n");
    }
    writer.text("    let mut rest = output.as_mut_slice();\n")?;
    for (field, value, root) in parts {
        writer.line(format_args!(
            "    rest = {{\n    let mut part = [0; {value}];\n    // {} the caller initializes the extension carrier.\n    let field = unsafe {{ &raw const (*input).{field} }};\n    // {} the caller initializes the selected explicit extension.\n    let len = unsafe {{ ",
            export::SAFETY_TAG, export::SAFETY_TAG
        ))?;
        writer.name(native::reference(dynamic, root, Root::Local)?)?;
        writer.line(format_args!(
            "::encode_value(field, &mut part) }}?;\n\
             let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;\n\
             runtime_interface::input::write_bytes(bytes, rest)?\n    }};\n"
        ))?;
    }
    writer.text("    Ok(EXTENSION_BYTES.saturating_sub(rest.len()))\n}\n")
}

/// Derives the Rust field name on `TransactionExtensions` for one extension field.
pub(crate) fn extension_field_name(field: &Field) -> Result<String, RenderError> {
    match &field.source {
        Some(source) => naming::field_name(source.as_bytes()),
        None => naming::field_name(field.name.as_bytes()),
    }
}

/// Finds the input and the C carrier of the named extension.
fn extension_input<'dynamic>(
    dynamic: &'dynamic Dynamic,
    c_name: &str,
) -> Result<(&'dynamic InputOperation, &'dynamic Composite, usize), RenderError> {
    dynamic
        .operations
        .iter()
        .filter_map(|operation| match operation.root {
            InputRoot::Composite(root) => dynamic
                .composite(root)
                .ok()
                .filter(|composite| composite.c_name == c_name)
                .map(|composite| (operation, composite, root)),
            InputRoot::CheckedCall(_) | InputRoot::CheckedInput(_) => None,
        })
        .next()
        .ok_or(RenderError::Malformed)
}

/// Writes one signature scheme's C wrapper and tags.
fn write_export(
    writer: &mut Source,
    scheme: &str,
    tags: [u8; 2],
    name: &str,
) -> Result<(), RenderError> {
    let helper = scheme.to_ascii_lowercase();
    writer.line(format_args!(
        "\n/// Encodes a signed extrinsic using a caller-provided {scheme} signature.\n///\n\
         /// # Safety\n/// The caller lends the selected inputs, all objects they reference, the output and its length slot.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {name}(\n\
         extensions: Option<NonNull<TransactionExtensions>>, account_id: Option<NonNull<AccountId32>>,\n\
         signature: Option<NonNull<{scheme}Signature>>, call: Option<NonNull<u8>>,\n\
         output: MutSlice, output_written: Option<NonNull<usize>>,\n) -> Status {{\n\
         // {} the C caller lends the buffers under the function contract.\n\
         crate::status::from_result(unsafe {{ encode_{helper}(extensions, account_id, signature, call, output, output_written) }})\n}}\n\n\
         /// Encodes a signed extrinsic using a caller-provided {scheme} signature.\n///\n\
         /// # Safety\n/// The caller lends the selected inputs, all objects they reference, the output and its length slot.\n\
         unsafe fn encode_{helper}(\n\
         extensions: Option<NonNull<TransactionExtensions>>, account_id: Option<NonNull<AccountId32>>,\n\
         signature: Option<NonNull<{scheme}Signature>>, call: Option<NonNull<u8>>,\n\
         output: MutSlice, output_written: Option<NonNull<usize>>,\n) -> Result<(), Status> {{\n\
         let inputs = Inputs {{ extensions, call, account: account_id }};\n\
         // {} the C caller lends the buffers under the function contract.\n\
         unsafe {{ encode(&inputs, signature, output, output_written, {tags:?}, |value| MultiSignature::{scheme}(&value.bytes)) }}\n}}\n",
        export::SAFETY_TAG,
        export::SAFETY_TAG,
    ))
}
