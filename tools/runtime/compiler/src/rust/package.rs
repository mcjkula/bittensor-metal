//! The three generated packages of one runtime: their manifests and roots, the identity of the
//! runtime, and the module of every layout and operation.
use crate::growth;
use crate::header::Target;
use crate::rust::dynamic::{Dynamic, InputKind, export, native};
use crate::rust::layout::Element;
use crate::rust::operation::{self, Call, ConstantKind};
use crate::rust::source::{self, Package};
use crate::rust::structure::{self, Codec, Prefix};
use crate::rust::{
    self, File, Interface, RenderError, call, decode, extension, extrinsic, naming, runtime_input,
    sequence, storage,
};
/// The directory of the interface package.
pub const INTERFACE_DIRECTORY: &str = "interface";
/// The directory of the C package.
pub const C_DIRECTORY: &str = "c";
/// The directory of the link root package.
pub const LINK_ROOT_DIRECTORY: &str = "link_root";
/// The `[lib]` section of the link root, which holds no test, doctest or benchmark.
const LINK_ROOT_LIBRARY: &str = "[lib]\ntest = false\ndoctest = false\nbench = false\n\n";
/// The interface manifest before features of its runtime require dependencies.
const INTERFACE_MANIFEST: Manifest = Manifest {
    directory: INTERFACE_DIRECTORY,
    name: "runtime_interface",
    subject: "The interface",
    library: "",
    dependencies: &["metadata", "runtime", "scale"],
};
/// The manifests of the three packages.
const MANIFESTS: [Manifest; 3] = [
    INTERFACE_MANIFEST,
    Manifest {
        directory: C_DIRECTORY,
        name: "runtime_interface_c",
        subject: "The C exports",
        library: "",
        dependencies: &["c", "crypto", "runtime", "runtime_interface", "scale", "zeroize"],
    },
    Manifest {
        directory: LINK_ROOT_DIRECTORY,
        name: "runtime_interface_link_root",
        subject: "The static library root",
        library: LINK_ROOT_LIBRARY,
        dependencies: &["c", "runtime_interface_c"],
    },
];
/// The manifest of one generated package, which inherits everything from the workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Manifest {
    /// The directory of the package.
    directory: &'static str,
    /// The package name.
    name: &'static str,
    /// The start of its description: what it holds.
    subject: &'static str,
    /// Its `[lib]` section, or nothing.
    library: &'static str,
    /// The workspace packages it depends on.
    dependencies: &'static [&'static str],
}
impl Manifest {
    /// Returns the text of the manifest for the runtime `spec_name`.
    fn text(self, spec_name: &str) -> String {
        let Self { directory: _, name, subject, library, dependencies } = self;
        let mut writer = format!(
            "[package]\nname = \"{name}\"\nversion.workspace = true\ndescription = \"{subject} of the runtime {spec_name}, generated from its metadata.\"\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\npublish.workspace = true\n\n{library}[dependencies]\n"
        );
        for dependency in dependencies {
            source::append(&mut writer, format_args!("{dependency}.workspace = true\n"));
        }
        writer.push_str("\n[lints]\nworkspace = true\n");
        writer
    }
}
/// The module of the interface that holds the runtime's identity.
const RUNTIME: &str = "runtime";
/// The failures of the encoders of checked layouts, written as they are.
const CHECK_TEXT: &str = "use scale::output::EncodeError;

/// Reasons the encoder of a layout that holds a `bool` or a `char` writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckedEncodeError {
    /// A `bool` field holds a byte other than 0 and 1.
    Bool,
    /// A `char` field holds a number that is not a Unicode scalar value.
    Char,
    /// The output holds fewer bytes than the encoding; the inner error says so.
    Output(EncodeError),
}
";
/// The items of the link root, written as they are.
const LINK_ROOT_TEXT: &str = "use core::panic::PanicInfo;

use c::panic;
use runtime_interface_c as _;

/// Ends every panic path in a call that fails the link.
#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    panic::path_survived()
}
";

/// The status conversion helper shared by every generated C export.
const STATUS_MODULE_TEXT: &str = "use c::status::Status;

/// Returns [`Status::Ok`] for a unit result, or the error status.
pub(crate) const fn from_result(result: Result<(), Status>) -> Status {
    match result {
        Ok(()) => Status::Ok,
        Err(status) => status,
    }
}
";

/// Returns the files of the three packages of `interface`, whose C target is `target`.
pub fn files(interface: &Interface, target: &Target<'_>) -> Result<Vec<File>, RenderError> {
    let spec_name = naming::text(target.identity.runtime_name);
    if !spec_name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)) {
        return Err(RenderError::Malformed);
    }
    let mut files = Vec::new();
    for manifest in MANIFESTS {
        let text = manifest.text(&spec_name);
        let file = File { path: format!("{}/Cargo.toml", manifest.directory), text };
        growth::push(&mut files, file, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    let packages = [
        (INTERFACE_DIRECTORY, interface_modules(interface, target, &spec_name)?),
        (C_DIRECTORY, export_modules(interface, target, &spec_name)?),
        (LINK_ROOT_DIRECTORY, link_root_modules(&spec_name)?),
    ];
    for (directory, package) in packages {
        for file in package.files(directory)? {
            growth::push(&mut files, file, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
    }
    Ok(files)
}

/// Returns whether the target needs shared decoder code.
fn has_decoders(interface: &Interface) -> bool {
    let fixed = !interface.sequences.is_empty() || !interface.fixed_outputs.is_empty();
    let tagged = !interface.fieldless_outputs.is_empty()
        || !interface.events.is_empty()
        || !interface.nested_results.is_empty();
    let records = interface.compact_records.needs_decode()
        || interface.borrowed_records.len() != 0
        || interface.owned_records.len() != 0;
    fixed || tagged || records
}

/// Returns the interface package: the runtime's identity, its layouts, calls and constants.
fn interface_modules(
    interface: &Interface,
    target: &Target<'_>,
    spec_name: &str,
) -> Result<Package, RenderError> {
    let mut package = Package::EMPTY;
    let root = package.module(&[])?;
    root.doc = format!(
        "The interface of the runtime `{spec_name}`, generated from its metadata.\n\nGenerated by Bittensor Metal for spec version {}. Every layout is `#[repr(C)]` and asserted against its declaration in the generated C header, and every encoder writes through the SCALE primitives of the `scale` crate.",
        target.identity.spec_version
    );
    root.attributes = vec![String::from("#![no_std]"), String::from("#![forbid(unsafe_code)]")];
    runtime_module(&mut package, target, spec_name)?;
    interface.wire_registry.write(
        &mut package,
        &[String::from("wire_registry")],
        "The shared static metadata registry for wire validation.",
    )?;
    extrinsic::write_interface(&mut package, &interface.extrinsic)?;
    let decoded_reached = decoded_layouts(interface)?;
    let reached = encoded_layouts(interface)?;
    let sequence = interface.sequence_outputs.as_ref();
    if has_decoders(interface)
        || interface.compact_records.len() != 0
        || sequence.is_some_and(sequence::output::Outputs::has_items)
    {
        decode::write_support(&mut package, interface, &decoded_reached)?;
    }
    write_checked_support(&mut package, interface, &reached)?;
    family_docs(&mut package, interface)?;
    for call in &interface.operations.calls {
        call::write_interface(&mut package, call)?;
    }
    for operation in &interface.dynamic.operations {
        if let InputKind::Call(indices) = &operation.kind {
            call::write_indices(
                &mut package,
                &operation.module,
                &operation.source,
                &operation.namespace,
                *indices,
            )?;
        }
    }
    write_variant_decoders(&mut package, interface)?;
    native::write(&mut package, &interface.dynamic, &interface.layouts)?;
    runtime_input::write_interface(&mut package, &interface.runtime_inputs)?;
    extension::write_interface(&mut package, &interface.extensions, &interface.dynamic)?;
    composite_docs(&mut package, &interface.dynamic)?;
    write_layouts(&mut package, interface, &reached, &decoded_reached)?;
    sequence::native::write(&mut package, interface)?;
    decode::owned::emit::write_interface(
        &mut package,
        &interface.layouts,
        &interface.owned_records,
    )?;
    decode::borrowed::emit::write_interface(&mut package, &interface.borrowed_records)?;
    decode::record::write_interface(&mut package, &interface.layouts, &interface.compact_records)?;
    storage::write_interface(&mut package, &interface.keys)?;
    storage::map::write_interface(&mut package, &interface.layouts, &interface.map_keys)?;
    decode::value::write_interface(&mut package, &interface.layouts, &interface.fixed_outputs)?;
    for constant in &interface.operations.constants {
        rust::constant::write_interface(&mut package, &interface.layouts, constant)?;
    }
    Ok(package)
}

/// Emits the `check` module when any reached encoded layout validates a `bool` or `char` field.
fn write_checked_support(
    package: &mut Package,
    interface: &Interface,
    reached: &[bool],
) -> Result<(), RenderError> {
    // reason: `reached` holds one entry per layout.
    if interface
        .layouts
        .items()
        .iter()
        .zip(reached)
        .any(|(layout, reached)| *reached && layout.checked)
    {
        let module = package.module(&[String::from(structure::CHECK)])?;
        module.doc =
            String::from("The failures of the encoders of layouts that hold a `bool` or a `char`.");
        module.items.text(CHECK_TEXT)?;
    }
    Ok(())
}

/// Emits the native decoders of tags and their nested payloads.
fn write_variant_decoders(package: &mut Package, interface: &Interface) -> Result<(), RenderError> {
    sequence::record::write_interface(package, interface)?;
    let layouts = &interface.layouts;
    decode::variant::event::write_interface(package, layouts, &interface.events)?;
    decode::variant::event::result::write_interface(package, layouts, &interface.nested_results)?;
    decode::variant::write_interface(package, &interface.fieldless_outputs)
}

/// Resolves the fixed layouts reached by the admitted operations' decoders.
fn decoded_layouts(interface: &Interface) -> Result<Vec<bool>, RenderError> {
    let mut decoded = Vec::new();
    let layouts = interface.sequences.iter().filter_map(|sequence| sequence.item.layout());
    let outputs = interface.fixed_outputs.iter().filter_map(decode::value::Output::layout);
    for index in layouts.chain(outputs).chain(interface.owned_records.layouts()) {
        growth::push(&mut decoded, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    for event in &interface.events {
        event.layouts(&mut decoded)?;
    }
    for sequence in &interface.sequences {
        if let sequence::Item::Record(record) = &sequence.item {
            record.layouts(&mut decoded)?;
        }
        if let sequence::Item::Tagged(tagged) = &sequence.item {
            tagged.layouts(&mut decoded)?;
        }
    }
    decode::variant::event::result::layouts(&interface.nested_results, &mut decoded)?;
    interface.layouts.reached(&decoded)
}

/// Marks the fixed layouts reached from the storage keys, constants, and call arguments.
fn encoded_layouts(interface: &Interface) -> Result<Vec<bool>, RenderError> {
    let mut roots = Vec::new();
    for call in &interface.operations.calls {
        if let Some(index) = call.arguments {
            growth::push(&mut roots, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
    }
    for constant in &interface.operations.constants {
        if let ConstantKind::Layout { index, literal: _ }
        | ConstantKind::Optional { element: Element::Layout(index), literal: _ } = constant.value
        {
            growth::push(&mut roots, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
    }
    for index in interface.dynamic.layouts()? {
        growth::push(&mut roots, index, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    for key in &interface.map_keys {
        growth::push(&mut roots, key.layout(), rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    runtime_input::add_roots(&interface.runtime_inputs, &mut roots)?;
    interface.layouts.reached(&roots)
}

/// Writes the fixed layouts of both encoders and decoders.
fn write_layouts(
    package: &mut Package,
    interface: &Interface,
    encoders: &[bool],
    decoders: &[bool],
) -> Result<(), RenderError> {
    // reason: both reachability tables hold one entry per layout, in order.
    for (index, ((layout, &encoded), &decoded)) in
        interface.layouts.items().iter().zip(encoders).zip(decoders).enumerate()
    {
        if !encoded && !decoded {
            continue;
        }
        let holder = interface.operations.calls.iter().find(|call| call.arguments == Some(index));
        let codec = if interface.map_keys.iter().any(|key| key.layout() == index) {
            Codec::Key
        } else {
            match (holder, encoded, decoded) {
                (Some(call), _, _) => Codec::Call(prefix(call)),
                (None, true, true) => Codec::Both,
                (None, true, false) => Codec::Encode,
                (None, false, _) => Codec::Decode,
            }
        };
        registry_docs(package, &layout.path.module, &layout.source)?;
        if layout.path.module.first().is_some_and(|family| family == sequence::SEQUENCE) {
            package.module(&[String::from(sequence::SEQUENCE)])?.doc =
                String::from("The fixed items of decoded sequences.");
        }
        let module = package.module(&layout.path.module)?;
        let doc = format!("The layout of {}.", layout.source);
        if module.doc.is_empty() {
            module.doc.clone_from(&doc);
        }
        structure::write(module, &interface.layouts, index, &doc, codec)?;
    }
    Ok(())
}

/// Writes the module of the runtime's identity.
fn runtime_module(
    package: &mut Package,
    target: &Target<'_>,
    spec_name: &str,
) -> Result<(), RenderError> {
    let module = package.module(&[String::from(RUNTIME)])?;
    module.doc = String::from("The identity of the runtime the interface is generated for.");
    let identity = &target.identity;
    let hash: Vec<String> =
        identity.metadata_hash.iter().map(|byte| format!("0x{byte:02X}")).collect();
    module.items.line(format_args!(
        "/// The runtime's `spec_name`.\npub const NAME: &str = \"{spec_name}\";\n\n/// The runtime's `spec_version`.\npub const SPEC_VERSION: u32 = {};\n\n/// The runtime's `transaction_version`.\npub const TRANSACTION_VERSION: u32 = {};\n\n/// The BLAKE2b-256 digest of the exact metadata bytes the interface is generated from.\npub const METADATA_HASH: [u8; {}] = [{}];\n",
        identity.spec_version,
        identity.transaction_version,
        identity.metadata_hash.len(),
        hash.join(", ")
    ))
}

/// Writes the doc comments of the family and pallet modules of the calls and constants.
fn family_docs(package: &mut Package, interface: &Interface) -> Result<(), RenderError> {
    let fixed = interface.operations.calls.iter().map(|call| (&call.module, &call.pallet));
    let dynamic =
        interface.dynamic.operations.iter().filter_map(|operation| match &operation.kind {
            InputKind::Call(_) => Some((&operation.module, &operation.namespace)),
            InputKind::Extension(_)
            | InputKind::RuntimeApi
            | InputKind::ViewFunction(_)
            | InputKind::Storage { prefix: _, hasher: _ } => None,
        });
    let mut calls = fixed.chain(dynamic).peekable();
    if calls.peek().is_some() {
        package.module(&[String::from(operation::CALLS)])?.doc =
            String::from("The calls, by pallet.");
    }
    for (module, pallet_name) in calls {
        let pallet = module.get(..2).ok_or(RenderError::Malformed)?;
        package.module(pallet)?.doc = format!("The calls of the pallet `{pallet_name}`.");
    }
    if !interface.operations.constants.is_empty() {
        package.module(&[String::from(operation::CONSTANTS)])?.doc =
            String::from("The constants of the pallets, decoded from the metadata, by pallet.");
    }
    for constant in &interface.operations.constants {
        let pallet = constant.module.get(..2).ok_or(RenderError::Malformed)?;
        package.module(pallet)?.doc = format!("The constants of the pallet `{}`.", constant.pallet);
    }
    Ok(())
}

/// Writes the doc comments of the registry modules above and at `module`, whose layout lays out
/// `source`, where they have none.
pub(crate) fn registry_docs(
    package: &mut Package,
    module: &[String],
    source: &str,
) -> Result<(), RenderError> {
    if module.first().map(String::as_str) != Some(naming::REGISTRY) {
        return Ok(());
    }
    for depth in 1..=module.len() {
        let path = module.get(..depth).ok_or(RenderError::Malformed)?;
        let entry = package.module(path)?;
        if !entry.doc.is_empty() {
            continue;
        }
        entry.doc = match path {
            [_] => String::from(
                "The types of the registry whose encoding has a fixed size, each in the module of its scale-info path.",
            ),
            [_, records] if records == "records" => {
                String::from("The decoded composite records, placed by their C occurrence.")
            }
            [_, ..] if depth == module.len() => format!("The type {source}."),
            [_, segments @ ..] => {
                format!("The types of the scale-info module `{}`.", segments.join("::"))
            }
            [] => {
                return Err(RenderError::Malformed);
            }
        };
    }
    Ok(())
}

/// Writes the doc comment of each module that holds a dynamic composite and has none: a
/// module of the registry, or of a call that holds only types.
fn composite_docs(package: &mut Package, dynamic: &Dynamic) -> Result<(), RenderError> {
    for composite in &dynamic.composites {
        let module = &composite.path.module;
        registry_docs(package, module, &composite.source)?;
        let Some(call) = dynamic.placed.get(module) else { continue };
        let entry = package.module(module)?;
        if entry.doc.is_empty() {
            entry.doc = if module.first().is_some_and(|family| family == operation::CALLS) {
                format!("The types of the call `{call}`.")
            } else {
                format!("The input types of `{call}`.")
            };
        }
    }
    Ok(())
}

/// Returns the C package: the export of every call and constant.
fn export_modules(
    interface: &Interface,
    target: &Target<'_>,
    spec_name: &str,
) -> Result<Package, RenderError> {
    let mut package = Package::EMPTY;
    let root = package.module(&[])?;
    root.doc = format!(
        "The C exports of the runtime `{spec_name}`, generated from its metadata.\n\nGenerated by Bittensor Metal. Every export returns a `Status`, never unwinds, and touches caller memory only after it has admitted the pointers that describe it."
    );
    root.attributes = vec![
        String::from("#![no_std]"),
        String::from(
            "#![expect(unsafe_code, reason = \"this crate exports the runtime's interface to C callers (UNSAFE-2 entry 1)\")]",
        ),
    ];
    let status = package.private_module(&[String::from("status")])?;
    status.doc = String::from("Status conversions shared by generated C exports.");
    status.items.text(STATUS_MODULE_TEXT)?;
    family_docs(&mut package, interface)?;
    for call in &interface.operations.calls {
        call::write_export(&mut package, &interface.layouts, call)?;
    }
    for constant in &interface.operations.constants {
        rust::constant::write_export(&mut package, &interface.layouts, constant)?;
    }
    export::write(&mut package, &interface.dynamic, &interface.layouts)?;
    if has_decoders(interface) || interface.sequence_outputs.is_some() {
        decode::export::write(&mut package, interface)?;
    }
    decode::variant::write_exports(&mut package, &interface.fieldless_outputs)?;
    decode::variant::event::write_exports(&mut package, &interface.events, &interface.layouts)?;
    decode::variant::event::result::write_exports(
        &mut package,
        &interface.layouts,
        &interface.nested_results,
    )?;
    decode::record::write_exports(&mut package, &interface.compact_records)?;
    decode::owned::emit::write_exports(&mut package, &interface.layouts, &interface.owned_records)?;
    decode::borrowed::emit::write_exports(&mut package, &interface.borrowed_records)?;
    sequence::export::write(&mut package, interface)?;
    sequence::record::write_exports(&mut package, &interface.sequence_records)?;
    if let Some(cursors) = &interface.event_cursors {
        cursors.write_exports(&mut package)?;
    }
    if let Some(outputs) = &interface.sequence_outputs {
        sequence::output::emit::write_exports(&mut package, outputs)?;
    }
    storage::write_exports(&mut package, &interface.layouts, &interface.keys, &interface.map_keys)?;
    decode::value::write_exports(&mut package, &interface.layouts, &interface.fixed_outputs)?;
    runtime_input::write_exports(&mut package, &interface.layouts, &interface.runtime_inputs)?;
    extension::write_exports(&mut package, &interface.extensions, &interface.dynamic)?;
    extrinsic::write_exports(&mut package, target, &interface.extrinsic, &interface.dynamic)?;
    composite_docs(&mut package, &interface.dynamic)?;
    Ok(package)
}

/// Returns the link root package: the static library of the base and the runtime's exports.
fn link_root_modules(spec_name: &str) -> Result<Package, RenderError> {
    let mut package = Package::EMPTY;
    let root = package.module(&[])?;
    root.doc = format!(
        "The root of the static library of the runtime `{spec_name}`.\n\nGenerated by Bittensor Metal. The library holds the base exports and the runtime's, and its panic handler fails the link on every path that reaches it."
    );
    root.attributes = vec![String::from("#![no_std]"), String::from("#![forbid(unsafe_code)]")];
    root.items.text(LINK_ROOT_TEXT)?;
    Ok(package)
}

/// Returns the prefix of `call`: its two indices.
const fn prefix(call: &Call) -> Prefix {
    let [pallet, index] = call.indices;
    Prefix { pallet, call: index }
}
