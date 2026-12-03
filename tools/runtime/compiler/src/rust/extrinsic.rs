//! The generated extrinsic cursor and its admitted metadata.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::decode::extrinsic;
use metadata::registry::TypeId;

use crate::header::Target;
use crate::model::Model;
use crate::model::operation::{ImplicitVersion, OperationDefinition, SignedTags};
use crate::names::{self, Case};
use crate::rust::source::Package;
use crate::rust::{self, RenderError, registry};
use crate::{cast, growth};

mod encode;
mod text;

/// The public module containing the runtime's extrinsic decoder.
const EXTRINSIC: &str = "extrinsic";

/// The address, call and signature required by the extrinsic model.
const PART_TYPES: usize = 3;

/// The admitted extrinsic data in the generated interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extrinsic {
    /// The accepted version bytes.
    versions: Vec<u8>,
    /// The address, call and signature ids in model order.
    parts: [TypeId; PART_TYPES],
    /// The explicit extension types and identifiers in manifest order.
    extensions: Vec<Extension>,
    /// The definitions reachable from all parts.
    registry_ids: BTreeSet<TypeId>,
    /// The generated traversal of the outer call.
    call: encode::Traversal,
    /// The wire tags of the runtime address and signature variants.
    tags: SignedTags,
}

impl Extrinsic {
    /// Returns the original type ids reachable from the extrinsic parts.
    pub(crate) const fn registry_ids(&self) -> &BTreeSet<TypeId> {
        &self.registry_ids
    }
}

/// One explicit extension in the signed extrinsic.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Extension {
    /// The extension identifier from the metadata.
    name: String,
    /// The original metadata id.
    type_id: TypeId,
    /// The version supplied by the runtime, for a version extension.
    implicit_version: Option<ImplicitVersion>,
}

const _: () =
    assert!(size_of::<Extension>() == 32, "an extension identifier, type id and implicit version",);

/// Lowers the model's extrinsic and explicit extension values.
pub fn lower<'metadata>(
    model: &Model<'metadata>,
    target: &Target<'metadata>,
    layouts: &rust::layout::Layouts,
    dynamic: &rust::dynamic::Dynamic,
) -> Result<Extrinsic, RenderError> {
    let (supported, parts, tags) = header(model)?;
    let max_versions = cast::widen_u32_to_usize(extrinsic::MAX_SUPPORTED_VERSIONS);
    let mut versions =
        growth::with_room(supported.len(), max_versions).map_err(RenderError::Growth)?;
    versions.extend_from_slice(supported);
    let mut extensions = Vec::new();
    let mut roots = Vec::from(parts);
    for operation in &model.operations {
        let OperationDefinition::Extension { parameters, implicit_version } = &operation.definition
        else {
            continue;
        };
        let [explicit, _] = parameters.as_slice() else { return Err(RenderError::Malformed) };
        let name =
            names::identifier(operation.name.operation, Case::Snake).map_err(RenderError::Name)?;
        let extension =
            Extension { name, type_id: explicit.ty, implicit_version: *implicit_version };
        growth::push(&mut extensions, extension, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        growth::push(&mut roots, explicit.ty, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    let registry_ids = registry::reachable(model, &roots)?;
    let call = encode::render(model, target, layouts, dynamic)?;
    Ok(Extrinsic { versions, parts, extensions, registry_ids, call, tags })
}

/// Returns the extrinsic versions and its address, call and signature types.
fn header<'metadata>(
    model: &Model<'metadata>,
) -> Result<(&'metadata [u8], [TypeId; PART_TYPES], SignedTags), RenderError> {
    for operation in &model.operations {
        if let OperationDefinition::Extrinsic { supported_versions, parameters, tags } =
            &operation.definition
        {
            let [address, call, signature] = parameters.as_slice() else {
                return Err(RenderError::Malformed);
            };
            return Ok((supported_versions, [address.ty, call.ty, signature.ty], *tags));
        }
    }
    Err(RenderError::Malformed)
}

/// Writes the static decoder and its registry, in separate modules for retention.
pub fn write_interface(package: &mut Package, extrinsic: &Extrinsic) -> Result<(), RenderError> {
    let module = package.module(&[String::from(EXTRINSIC)])?;
    module.doc = if extrinsic.tags.raw_address.is_some() {
        String::from("The extrinsic decoder and raw-address encoder of this runtime.")
    } else {
        String::from("The extrinsic decoder of this runtime.")
    };
    let output = &mut module.items;
    output.text(text::NATIVE_IMPORTS)?;
    if extrinsic.tags.raw_address.is_some() {
        output.text(text::NATIVE_RAW_IMPORTS)?;
    }
    output.text("/// The explicit extension types in signed extrinsic order.\n")?;
    output.text("const EXTENSIONS: &[Extension] = &[\n")?;
    for extension in &extrinsic.extensions {
        output.line(format_args!(
            "Extension {{ identifier: b{:?}, type_id: TypeId::new({}) }},",
            extension.name,
            extension.type_id.get()
        ))?;
    }
    output.text("];\n")?;
    let [address, call, signature] = extrinsic.parts;
    if let Some(raw_tag) = extrinsic.tags.raw_address {
        let [ed25519, sr25519, ecdsa] = extrinsic.tags.signatures;
        output.line(format_args!(
            "\n/// The tag of `MultiAddress::Raw` for this runtime.\n\
             const RAW_TAG: u8 = {raw_tag};\n\n\
             /// The tag of `MultiSignature::Ed25519` for this runtime.\n\
             const ED25519_SIGNATURE_TAG: u8 = {ed25519};\n\n\
             /// The tag of `MultiSignature::Sr25519` for this runtime.\n\
             const SR25519_SIGNATURE_TAG: u8 = {sr25519};\n\n\
             /// The tag of `MultiSignature::Ecdsa` for this runtime.\n\
             const ECDSA_SIGNATURE_TAG: u8 = {ecdsa};\n\n\
             /// The tag of `MultiAddress::Raw`, when the runtime's address type declares it.\n\
             pub const RAW_ADDRESS_TAG: Option<u8> = Some(RAW_TAG);"
        ))?;
    } else {
        output.text(
            "\n/// The tag of `MultiAddress::Raw`, when the runtime's address type declares it.\n\
             pub const RAW_ADDRESS_TAG: Option<u8> = None;\n",
        )?;
    }
    output.line(format_args!(
        "\n/// The admitted type and version data of the extrinsic.\n\
         pub const DECODER: StaticDecoder = StaticDecoder {{\n\
         versions: &{:?}, extensions: EXTENSIONS, address: TypeId::new({}),\n\
         signature: TypeId::new({}), call: TypeId::new({}), registry: &crate::wire_registry::REGISTRY,\n}};",
        extrinsic.versions,
        address.get(),
        signature.get(),
        call.get()
    ))?;
    if extrinsic.tags.raw_address.is_some() {
        output.text(text::NATIVE_RAW_ENCODERS)?;
    }
    Ok(())
}

/// Writes both exports of the generated extrinsic cursor.
pub fn write_exports(
    package: &mut Package,
    target: &Target<'_>,
    extrinsic: &Extrinsic,
    dynamic: &rust::dynamic::Dynamic,
) -> Result<(), RenderError> {
    encode::write_exports(package, target, dynamic, extrinsic)?;
    let call = package.module(&[String::from(EXTRINSIC), String::from("call")])?;
    call.doc = String::from("The checked C traversal of the outer call.");
    call.items.append(&extrinsic.call.call)?;
    for part in &extrinsic.call.parts {
        let module =
            package.module(&[String::from(EXTRINSIC), String::from("call"), part.name.clone()])?;
        module.doc.clone_from(&part.doc);
        module.items.append(&part.source)?;
    }
    encode::standalone::support(package, dynamic)?;
    let module = package.module(&[String::from(EXTRINSIC)])?;
    module.doc = format!("Exports for `{}`.", target.extrinsic.cursor_type);
    let output = &mut module.items;
    output.text(text::C_IMPORTS)?;
    output.text(text::C_CURSOR)?;
    output.line(format_args!(
        "/// Opens the cursor over a length-prefixed extrinsic.\n///\n\
         /// # Safety\n/// The input lends readable bytes and `output_cursor` is writable when admitted.\n\
         #[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(\n\
         encoded: Slice, output_cursor: Option<NonNull<Cursor>>,\n\
         ) -> Status {{\n\
         // SAFETY: the caller lends the input and the output for the call.\n\
         crate::status::from_result(unsafe {{ open(encoded, output_cursor) }})\n}}\n",
        target.extrinsic.cursor_function,
    ))?;
    output.line(format_args!(
        "/// Reads the next extrinsic part, or reports exhaustion.\n///\n\
         /// # Safety\n/// The cursor was opened by the decode export, its input is still lent, and the\n\
         /// cursor and outputs are writable when admitted.\n#[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {}(\n\
         cursor: Option<NonNull<Cursor>>, output_part: Option<NonNull<ExtrinsicPart>>,\n\
         output_has_value: Option<NonNull<u8>>,\n) -> Status {{\n\
         // SAFETY: the caller lends the cursor, its input and both outputs for the call.\n\
         crate::status::from_result(unsafe {{ next(cursor, output_part, output_has_value) }})\n}}\n",
        target.extrinsic.cursor_next_function,
    ))?;
    output.text(text::C_OPERATIONS)
}
